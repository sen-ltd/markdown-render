use axum::{
    extract::Query,
    http::header,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::error::ApiError;
use crate::renderer::{self, Flavor, RenderOptions, Rendered};

const DEFAULT_MAX_MARKDOWN_LEN: usize = 100_000;

fn max_markdown_len() -> usize {
    std::env::var("MAX_MARKDOWN_LEN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MAX_MARKDOWN_LEN)
}

/// POST /render body schema.
///
/// `flavor` and `safe` default to `commonmark` and `true` respectively
/// when omitted, matching the `RenderOptions::default()` behaviour.
#[derive(Debug, Deserialize)]
pub struct RenderRequest {
    pub markdown: Option<String>,
    #[serde(default)]
    pub flavor: Flavor,
    #[serde(default = "default_safe")]
    pub safe: bool,
}

fn default_safe() -> bool {
    true
}

impl RenderRequest {
    fn validate_and_unpack(self) -> Result<(String, RenderOptions), ApiError> {
        let md = self
            .markdown
            .ok_or_else(|| ApiError::BadRequest("missing 'markdown' field".into()))?;
        if md.is_empty() {
            return Err(ApiError::BadRequest("'markdown' must not be empty".into()));
        }
        let limit = max_markdown_len();
        if md.len() > limit {
            return Err(ApiError::PayloadTooLarge { limit });
        }
        Ok((
            md,
            RenderOptions {
                flavor: self.flavor,
                safe: self.safe,
            },
        ))
    }
}

/// POST /render — JSON in, JSON out.
pub async fn render_post(
    Json(req): Json<RenderRequest>,
) -> Result<Json<Rendered>, ApiError> {
    let (md, opts) = req.validate_and_unpack()?;
    Ok(Json(renderer::render(&md, opts)))
}

/// POST /render/html — JSON in, raw HTML out.
pub async fn render_html_post(
    Json(req): Json<RenderRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let (md, opts) = req.validate_and_unpack()?;
    let rendered = renderer::render(&md, opts);
    Ok((
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        rendered.html,
    ))
}

#[derive(Debug, Deserialize)]
pub struct RenderGetQuery {
    pub text: Option<String>,
    pub flavor: Option<Flavor>,
    pub safe: Option<bool>,
}

/// GET /render?text=... — shortcut for small snippets. Same limit applies.
pub async fn render_get(
    Query(q): Query<RenderGetQuery>,
) -> Result<Json<Rendered>, ApiError> {
    let md = q
        .text
        .ok_or_else(|| ApiError::BadRequest("missing 'text' query param".into()))?;
    if md.is_empty() {
        return Err(ApiError::BadRequest("'text' must not be empty".into()));
    }
    let limit = max_markdown_len();
    if md.len() > limit {
        return Err(ApiError::PayloadTooLarge { limit });
    }
    let opts = RenderOptions {
        flavor: q.flavor.unwrap_or_default(),
        safe: q.safe.unwrap_or(true),
    };
    Ok(Json(renderer::render(&md, opts)))
}
