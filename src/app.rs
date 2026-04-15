use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};

use crate::logging;
use crate::routes::{health, render};

/// Build the application router. Kept separate from `main` so tests can
/// instantiate it without binding a TCP socket.
///
/// We disable axum's default body limit (2 MB) because we enforce our own
/// `MAX_MARKDOWN_LEN` cap inside the handler — that way we can return our
/// structured `{error, detail}` 413 instead of axum's default 413 body.
pub fn build_app() -> Router {
    Router::new()
        .route("/", get(health::index))
        .route("/health", get(health::health))
        .route(
            "/render",
            post(render::render_post).get(render::render_get),
        )
        .route("/render/html", post(render::render_html_post))
        .layer(DefaultBodyLimit::disable())
        .layer(axum::middleware::from_fn(logging::log_requests))
}
