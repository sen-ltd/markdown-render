use axum::{response::IntoResponse, Json};
use serde_json::json;

use crate::PULLDOWN_CMARK_VERSION;

pub async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "cmark_version": PULLDOWN_CMARK_VERSION,
    }))
}

pub async fn index() -> impl IntoResponse {
    let body = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>markdown-render</title>
<style>
  body { font-family: -apple-system, system-ui, sans-serif; max-width: 760px; margin: 2rem auto; padding: 0 1rem; color: #222; }
  h1 { margin-bottom: 0; }
  code { background: #f4f4f4; padding: 1px 4px; border-radius: 3px; }
  pre { background: #f4f4f4; padding: 1rem; border-radius: 4px; overflow-x: auto; }
  textarea { width: 100%; height: 180px; font-family: ui-monospace, monospace; padding: 8px; }
  .out { border: 1px solid #ddd; padding: 1rem; border-radius: 4px; min-height: 80px; }
</style>
</head>
<body>
<h1>markdown-render</h1>
<p>A tiny Rust + axum + pulldown-cmark service. Endpoints:</p>
<ul>
  <li><code>POST /render</code> — JSON body <code>{markdown, flavor, safe}</code> → <code>{html, word_count, headings}</code></li>
  <li><code>POST /render/html</code> — same input, raw <code>text/html</code> response</li>
  <li><code>GET  /render?text=...</code> — GET shortcut for small content</li>
  <li><code>GET  /health</code> — <code>{status, version, cmark_version}</code></li>
</ul>
<h2>Try it</h2>
<textarea id="md"># Hello

**Bold** and *italic*.

- [x] one
- [ ] two</textarea>
<p><button onclick="go()">Render</button></p>
<div class="out" id="out"></div>
<script>
async function go() {
  const r = await fetch('/render', {
    method: 'POST',
    headers: {'content-type': 'application/json'},
    body: JSON.stringify({markdown: document.getElementById('md').value, flavor: 'gfm'})
  });
  const j = await r.json();
  document.getElementById('out').innerHTML = j.html;
}
</script>
</body>
</html>
"#;
    (
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        body,
    )
}
