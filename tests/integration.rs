//! Integration tests. Drives the full router via `tower::ServiceExt::oneshot`,
//! so nothing binds a TCP socket and the suite finishes in milliseconds.

use axum::{
    body::{Body, Bytes},
    http::{header, Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use markdown_render::app;

async fn body_bytes(body: Body) -> Bytes {
    body.collect().await.unwrap().to_bytes()
}

async fn body_json(body: Body) -> Value {
    let b = body_bytes(body).await;
    serde_json::from_slice(&b).unwrap()
}

fn post_json(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

#[tokio::test]
async fn health_ok() {
    let app = app::build_app();
    let res = app
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    assert_eq!(json["status"], "ok");
    assert!(json["version"].is_string());
    assert_eq!(json["cmark_version"], "0.12");
}

#[tokio::test]
async fn root_serves_html_demo() {
    let app = app::build_app();
    let res = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res
        .headers()
        .get(header::CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(ct.starts_with("text/html"));
    let body = body_bytes(res.into_body()).await;
    let s = std::str::from_utf8(&body).unwrap();
    assert!(s.contains("markdown-render"));
    assert!(s.contains("/render"));
}

#[tokio::test]
async fn render_basic_markdown() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json(
            "/render",
            json!({ "markdown": "# Hello\n\n**Bold** and *italic*.\n\n- a\n- b" }),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    let html = json["html"].as_str().unwrap();
    assert!(html.contains("<h1>Hello</h1>"));
    assert!(html.contains("<strong>Bold</strong>"));
    assert!(html.contains("<em>italic</em>"));
    assert!(html.contains("<li>a</li>"));
    assert_eq!(json["headings"][0]["text"], "Hello");
    assert_eq!(json["headings"][0]["anchor"], "hello");
    assert_eq!(json["headings"][0]["level"], 1);
}

#[tokio::test]
async fn render_safe_mode_escapes_script_tag() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json(
            "/render",
            json!({ "markdown": "<script>alert(1)</script>" }),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    let html = json["html"].as_str().unwrap();
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("<script>"));
}

#[tokio::test]
async fn render_unsafe_mode_allows_raw_html() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json(
            "/render",
            json!({
                "markdown": "<div class=\"box\">hi</div>",
                "safe": false
            }),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    let html = json["html"].as_str().unwrap();
    assert!(html.contains("<div class=\"box\">"));
}

#[tokio::test]
async fn render_gfm_task_list_and_table() {
    let app = app::build_app();
    let md = "\
| h1 | h2 |
|----|----|
| a  | b  |

- [x] done
- [ ] todo
";
    let res = app
        .oneshot(post_json(
            "/render",
            json!({ "markdown": md, "flavor": "gfm" }),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    let html = json["html"].as_str().unwrap();
    assert!(html.contains("<table>"));
    assert!(html.contains("type=\"checkbox\""));
}

#[tokio::test]
async fn render_word_count_and_multiple_headings() {
    let app = app::build_app();
    let md = "# First\n\n## Second\n\nOne two three.";
    let res = app
        .oneshot(post_json("/render", json!({ "markdown": md })))
        .await
        .unwrap();
    let json = body_json(res.into_body()).await;
    assert_eq!(json["headings"].as_array().unwrap().len(), 2);
    // "First" + "Second" + "One two three." = 5 words
    assert_eq!(json["word_count"], 5);
}

#[tokio::test]
async fn render_html_endpoint_returns_raw_html() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json(
            "/render/html",
            json!({ "markdown": "- [x] done\n- [ ] todo", "flavor": "gfm" }),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res
        .headers()
        .get(header::CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(ct.starts_with("text/html"));
    let body = body_bytes(res.into_body()).await;
    let s = std::str::from_utf8(&body).unwrap();
    assert!(s.contains("type=\"checkbox\""));
    assert!(s.contains("<ul>"));
}

#[tokio::test]
async fn render_get_shortcut() {
    let app = app::build_app();
    let res = app
        .oneshot(
            Request::builder()
                .uri("/render?text=%23%20Hi")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res.into_body()).await;
    assert!(json["html"].as_str().unwrap().contains("<h1>Hi</h1>"));
}

#[tokio::test]
async fn render_empty_markdown_is_422() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json("/render", json!({ "markdown": "" })))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json = body_json(res.into_body()).await;
    assert_eq!(json["error"], "bad_request");
}

#[tokio::test]
async fn render_missing_markdown_is_422() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json("/render", json!({})))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json = body_json(res.into_body()).await;
    assert_eq!(json["error"], "bad_request");
}

#[tokio::test]
async fn render_oversize_is_413() {
    // Build a body that exceeds the default 100_000-byte limit. We avoid
    // fiddling with env vars here so this test doesn't race with the
    // others (cargo test runs in parallel and env is process-global).
    let big = "a ".repeat(60_000); // 120_000 bytes
    let app = app::build_app();
    let res = app
        .oneshot(post_json("/render", json!({ "markdown": big })))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let json = body_json(res.into_body()).await;
    assert_eq!(json["error"], "payload_too_large");
}

#[tokio::test]
async fn render_headings_have_slug_anchors() {
    let app = app::build_app();
    let md = "# Getting Started\n\n## Install From Source\n\n### C++ Notes";
    let res = app
        .oneshot(post_json("/render", json!({ "markdown": md })))
        .await
        .unwrap();
    let json = body_json(res.into_body()).await;
    let headings = json["headings"].as_array().unwrap();
    assert_eq!(headings.len(), 3);
    assert_eq!(headings[0]["anchor"], "getting-started");
    assert_eq!(headings[1]["anchor"], "install-from-source");
    assert_eq!(headings[2]["anchor"], "c-notes");
}

#[tokio::test]
async fn render_explicit_link_syntax() {
    let app = app::build_app();
    let res = app
        .oneshot(post_json(
            "/render",
            json!({ "markdown": "visit [sen](https://sen.ltd) today" }),
        ))
        .await
        .unwrap();
    let json = body_json(res.into_body()).await;
    let html = json["html"].as_str().unwrap();
    assert!(html.contains("href=\"https://sen.ltd\""));
}
