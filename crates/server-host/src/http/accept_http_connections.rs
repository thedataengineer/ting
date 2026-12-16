//! The machine server's HTTP accept loop.

use super::{serve_http_connection, HttpShared};
use crate::daemon::{listener_ready, lock_ignoring_poison, ACCEPT_RETRY};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Polls `listener` for connections until `stopping` is set, as the socket's accept loop does: the bounded
/// poll rechecks `stopping` on every wake, so a stop needs no wake connection to end it. Returns if the
/// listener cannot be made nonblocking. Each accepted stream is restored to blocking I/O, kept in
/// `connections` (a clone, so a stop can shut it) and served on its own thread (`serve_http_connection`),
/// which removes it when the connection ends. Other accept errors pause `ACCEPT_RETRY` before the next poll;
/// a WouldBlock goes straight to the next bounded poll, with no pause. A stream that cannot be made blocking or
/// cloned is dropped.
pub fn accept_http_connections(
    listener: TcpListener,
    shared: Arc<HttpShared>,
    connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    stopping: Arc<AtomicBool>,
) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !stopping.load(Ordering::SeqCst) {
        if !listener_ready(&listener, &stopping) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &stopping) else {
            continue;
        };
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        lock_ignoring_poison(&connections).insert(id, handle);
        let (shared, connections) = (shared.clone(), connections.clone());
        std::thread::spawn(move || {
            // A panic anywhere in serving still reaches the removal below; otherwise the kept clone holds the
            // socket open and the client waits forever.
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = serve_http_connection(stream, &shared);
            }));
            lock_ignoring_poison(&connections).remove(&id);
        });
    }
}

fn accept_stream(listener: &TcpListener, stopping: &AtomicBool) -> Option<TcpStream> {
    let stream = listener.accept();
    if stopping.load(Ordering::SeqCst) {
        return None;
    }
    match stream {
        Ok((stream, _)) => {
            // macOS inherits O_NONBLOCK from the listener; serving requires blocking stream I/O.
            stream.set_nonblocking(false).ok()?;
            Some(stream)
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(_) => {
            std::thread::sleep(ACCEPT_RETRY);
            None
        }
    }
}
