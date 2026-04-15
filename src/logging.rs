use axum::{extract::Request, middleware::Next, response::Response};
use std::time::Instant;

/// Minimal structured JSON request logger emitted to stderr. One line per
/// request so it plays nice with `kubectl logs` and any JSON log collector.
pub async fn log_requests(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = req.method().to_string();
    let path = req.uri().path().to_string();

    let response = next.run(req).await;
    let status = response.status().as_u16();
    let elapsed_us = start.elapsed().as_micros();

    eprintln!(
        r#"{{"event":"request","method":"{}","path":"{}","status":{},"elapsed_us":{}}}"#,
        escape(&method),
        escape(&path),
        status,
        elapsed_us
    );

    response
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_quotes_and_backslashes() {
        assert_eq!(escape(r#"foo"bar"#), r#"foo\"bar"#);
        assert_eq!(escape(r#"a\b"#), r#"a\\b"#);
        assert_eq!(escape("plain"), "plain");
    }
}
