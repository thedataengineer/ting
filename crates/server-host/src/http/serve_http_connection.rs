//! One HTTP connection to the machine server, from its first request to close.

use super::find_header::find_header;
use super::{answer_http_request, read_http_request, write_http_response};
use super::{HttpReadError, HttpResponse, HttpShared};
use crate::maintenance::wall_clock_ms;
use std::io::{self, BufReader, Read};
use std::net::{Shutdown, TcpStream};
use std::time::Duration;

/// How long each read of a refused connection waits for more client bytes; a read that hears nothing in that
/// time ends the drain and the connection closes. Closing a socket with unread bytes makes macOS and Linux
/// send a reset, which can destroy the refusal before the client reads it; a client that is still sending its
/// body is mid-send, so a short wait catches the rest of it.
const DRAIN_WAIT: Duration = Duration::from_secs(1);

/// The most client bytes a refused connection reads and discards before it closes: enough for the body a
/// refused request is likely still sending. It bounds the bytes, not the time: `DRAIN_WAIT` applies to each
/// read and there is no total deadline, so a client that sends a few bytes under `DRAIN_WAIT` apart holds
/// the thread until it stops, closes or reaches the cap.
const DRAIN_CAP: u64 = 64 * 1024;

/// Answers the requests on `stream` (blocking) one after another until the client closes it: returns Ok when
/// it closes between requests, and after answering a request that carries `Connection: close` (the response
/// says `Connection: close` too). A malformed, too-large, unlengthed `POST` or transfer-encoded request is
/// answered with its status (400, 413, 411, 501) and `Connection: close`, then the connection is closed, since
/// where the next request starts is unknown: the write side is shut first and what the client still sends is
/// read and discarded (up to `DRAIN_CAP` bytes, waiting at most `DRAIN_WAIT` for each read), so the close
/// does not reset the connection before the client reads the refusal. An I/O error while reading ends the
/// connection unanswered, returned as its error. Each request read is client activity and stamps
/// `engine.last_call` before it is answered, as a socket line does, so a long call counts from when it
/// arrived. Returns the first I/O error otherwise.
pub fn serve_http_connection(stream: TcpStream, shared: &HttpShared) -> io::Result<()> {
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    loop {
        let request = match read_http_request(&mut reader) {
            Ok(Some(request)) => request,
            Ok(None) => return Ok(()),
            Err(error) => {
                write_http_response(&mut writer, &refusal(error, shared)?)?;
                close_after_refusal(&writer);
                return Ok(());
            }
        };
        shared.engine.last_call.touch(wall_clock_ms());
        let (mut response, panicked) = answer_without_panic(shared, || answer_http_request(&request, shared));
        let close = panicked
            || find_header(&request.headers, "Connection")
                .is_some_and(|value| value.split(',').any(|token| token.trim().eq_ignore_ascii_case("close")));
        if close {
            response.headers.push(close_header());
        }
        write_http_response(&mut writer, &response)?;
        if close {
            return Ok(());
        }
    }
}

/// What `answer` returns, or a 500 when it panics (and `true`): the panic is already reported by the panic hook,
/// and a connection whose request thread dies unanswered stays open at the client, which waits forever. The
/// 500 closes the connection, as the state after a panic is not known.
pub(super) fn answer_without_panic(
    shared: &HttpShared,
    answer: impl FnOnce() -> HttpResponse,
) -> (HttpResponse, bool) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(answer)) {
        Ok(response) => (response, false),
        Err(_) => (
            HttpResponse {
                headers: vec![("Ccting-Server-Pid".to_string(), shared.server_pid.to_string())],
                ..HttpResponse::empty(500)
            },
            true,
        ),
    }
}

/// The response to a request that could not be read, or the I/O error that stopped it.
fn refusal(error: HttpReadError, shared: &HttpShared) -> io::Result<HttpResponse> {
    Ok(HttpResponse {
        headers: vec![
            close_header(),
            ("Ccting-Server-Pid".to_string(), shared.server_pid.to_string()),
        ],
        ..HttpResponse::empty(match error {
            HttpReadError::Malformed => 400,
            HttpReadError::TooLarge => 413,
            HttpReadError::LengthRequired => 411,
            HttpReadError::UnsupportedTransferEncoding => 501,
            HttpReadError::Io(error) => return Err(error),
        })
    })
}

/// Shuts the write side after a refusal and discards what the client still sends; the connection is
/// closing whatever happens, so errors here change nothing and are not reported.
fn close_after_refusal(stream: &TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(DRAIN_WAIT));
    let _ = io::copy(&mut stream.take(DRAIN_CAP), &mut io::sink());
}

fn close_header() -> (String, String) {
    ("Connection".to_string(), "close".to_string())
}
