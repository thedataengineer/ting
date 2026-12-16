//! The machine server's MCP streamable HTTP transport on 127.0.0.1 (spec items 20 and 21): the listener on the
//! port recorded in the state dir (picked by install or the server, whichever needs it first), started and
//! stopped with the server, HTTP/1.1 read and written with std alone, `POST /mcp` answered by the same
//! `Session` a socket line is, the session an `initialize` POST's `Ccting-*` headers give, scoped as a
//! socket client's hello would scope it, and the client side botlink and `<program> daemon` use.

mod accept_http_connections;
mod answer_http_request;
mod answer_mcp_delete;
mod answer_mcp_post;
mod find_header;
mod http_exchange;
mod http_listener;
mod http_listener_stop;
mod http_probe;
mod http_read_error;
mod http_request;
mod http_response;
mod http_response_empty;
mod http_session_entry;
mod http_session_idle;
mod http_sessions;
mod http_sessions_end;
mod http_sessions_find;
mod http_sessions_open;
mod http_shared;
mod is_local_host;
mod is_local_origin;
mod max_http_body_bytes;
mod max_http_sessions;
mod new_session_id;
mod peers_from_headers;
mod pick_free_port;
mod probe_http_server;
mod push_header_lines;
mod read_http_message;
mod read_http_port;
mod read_http_request;
mod read_http_response;
mod record_http_port;
mod serve_http_connection;
mod start_http_listener;
mod write_http_response;

pub use accept_http_connections::accept_http_connections;
pub use answer_http_request::answer_http_request;
pub use answer_mcp_delete::answer_mcp_delete;
pub use answer_mcp_post::answer_mcp_post;
pub use find_header::find_header;
pub use http_exchange::http_exchange;
pub use http_listener::HttpListener;
pub use http_probe::HttpProbe;
pub use http_read_error::HttpReadError;
pub use http_request::HttpRequest;
pub use http_response::HttpResponse;
pub use http_sessions::HttpSessions;
pub use http_shared::HttpShared;
pub use is_local_host::is_local_host;
pub use is_local_origin::is_local_origin;
pub use max_http_body_bytes::MAX_HTTP_BODY_BYTES;
pub use new_session_id::new_session_id;
pub use peers_from_headers::peers_from_headers;
pub use pick_free_port::pick_free_port;
pub use probe_http_server::probe_http_server;
pub use read_http_port::read_http_port;
pub use read_http_request::read_http_request;
pub use read_http_response::read_http_response;
pub use record_http_port::record_http_port;
pub use serve_http_connection::serve_http_connection;
pub use start_http_listener::start_http_listener;
pub use write_http_response::write_http_response;

#[cfg(test)]
mod test_shared;

#[cfg(test)]
mod answer_http_request_tests;
#[cfg(test)]
mod serve_http_connection_tests;
#[cfg(test)]
mod answer_mcp_delete_tests;
#[cfg(test)]
mod answer_mcp_post_tests;
#[cfg(test)]
mod find_header_tests;
#[cfg(test)]
mod http_sessions_end_tests;
#[cfg(test)]
mod http_sessions_find_tests;
#[cfg(test)]
mod http_sessions_open_tests;
#[cfg(test)]
mod is_local_host_tests;
#[cfg(test)]
mod is_local_origin_tests;
#[cfg(test)]
mod new_session_id_tests;
#[cfg(test)]
mod peers_from_headers_tests;
#[cfg(test)]
mod push_header_lines_tests;
#[cfg(test)]
mod read_http_port_tests;
#[cfg(test)]
mod read_http_request_tests;
#[cfg(test)]
mod read_http_response_tests;
#[cfg(test)]
mod write_http_response_tests;
