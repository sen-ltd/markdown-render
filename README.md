# markdown-render

A tiny HTTP service that renders Markdown to HTML. Written in Rust with [axum](https://github.com/tokio-rs/axum) and [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) — the fastest CommonMark parser in the Rust ecosystem. The final Alpine image is under 10 MB.

It is the drop-in fast sibling of SEN's PHP [`markdown-api`](https://github.com/sen-ltd/markdown-api) (entry #133). Same request / response contract, same safe-by-default posture, but the whole pipeline runs through a pull-parser instead of a tree-building one. If you already wrote client code against `markdown-api`, pointing it at `markdown-render` needs no changes.

```sh
docker build -t markdown-render .
docker run --rm -p 8000:8000 markdown-render
```

```sh
$ curl -sS -X POST http://localhost:8000/render \
    -H 'Content-Type: application/json' \
    -d '{"markdown": "# Hello\n\n**Bold** and *italic*.\n\n- a\n- b"}' | jq '.html, .word_count, .headings'
"<h1>Hello</h1>\n<p><strong>Bold</strong> and <em>italic</em>.</p>\n<ul>\n<li>a</li>\n<li>b</li>\n</ul>\n"
7
[
  {
    "level": 1,
    "text": "Hello",
    "anchor": "hello"
  }
]
```

## Endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| `GET`  | `/` | Minimal HTML demo with a textarea that POSTs to `/render` |
| `GET`  | `/health` | `{status, version, cmark_version}` — for liveness probes |
| `POST` | `/render` | JSON in, JSON out: `{html, word_count, headings[]}` |
| `POST` | `/render/html` | Same JSON input, returns raw `text/html` |
| `GET`  | `/render?text=...` | URL-shortcut for small snippets |

### Request body

```json
{
  "markdown": "# Hello\n\n- [x] done\n- [ ] todo",
  "flavor": "gfm",
  "safe": true
}
```

| Field | Type | Default | |
| --- | --- | --- | --- |
| `markdown` | string (required) | — | The source text |
| `flavor` | `"commonmark" \| "gfm"` | `"commonmark"` | `gfm` enables tables, task lists, strikethrough, footnotes |
| `safe` | boolean | `true` | When true, raw HTML (`<script>`, `<iframe>`, …) in the source is escaped before parsing so it renders as text |

### Response body

```json
{
  "html": "<h1>Hello</h1>\n<ul>\n<li><input disabled=\"\" type=\"checkbox\" checked=\"\"/>\ndone</li>\n<li><input disabled=\"\" type=\"checkbox\"/>\ntodo</li>\n</ul>\n",
  "word_count": 3,
  "headings": [
    { "level": 1, "text": "Hello", "anchor": "hello" }
  ]
}
```

`headings` is a flat list (not a tree) because flat lists are trivially reshaped into a tree in the consumer when needed, while a tree is awkward to flatten. Anchors follow a GitHub-style slug algorithm implemented in [`src/slugify.rs`](src/slugify.rs).

## Safe mode

By default the service pre-escapes `<` and `>` in the source before handing it to pulldown-cmark. That strictly prevents raw `<script>`, `<iframe>`, `<img onerror=…>`, etc. from reaching the rendered HTML — they come out as visible text.

Why pre-escape instead of post-sanitize with [ammonia](https://github.com/rust-ammonia/ammonia)? ammonia is an excellent HTML sanitizer, but it pulls in `html5ever`, which is several megabytes of code whose job is parsing HTML again after we already rendered it. For a Markdown-to-HTML service where the security policy is *"no raw HTML at all, ever"*, pre-escaping `<` and `>` is a two-character substitution that happens in a single pass over the input and ships in a ~10 MB total image.

The tradeoff is that it is also strictly more aggressive: CommonMark angle-bracket autolinks (`<https://example.com>`) stop working in safe mode because their delimiters get escaped. Use explicit `[text](url)` links instead, or set `safe: false` if you specifically need raw HTML passthrough and you trust the source.

## Configuration

| Env var | Default | |
| --- | --- | --- |
| `PORT` | `8000` | Port to bind |
| `HOST` | `0.0.0.0` | Interface to bind |
| `MAX_MARKDOWN_LEN` | `100000` | Source size cap in bytes; oversize returns `413` |

## Errors

| Status | Body | When |
| --- | --- | --- |
| `413` | `{"error": "payload_too_large", "detail": "..."}` | Body exceeds `MAX_MARKDOWN_LEN` |
| `422` | `{"error": "bad_request", "detail": "..."}` | Missing `markdown` field, empty string, malformed JSON |

## Development

```sh
cargo test          # 46 tests: 27 unit + 14 integration + 5 slugify
cargo run           # listens on :8000
```

Integration tests build the full router via `tower::ServiceExt::oneshot` — no bound sockets, no live HTTP. The whole suite finishes in milliseconds.

## Comparison with markdown-api (PHP)

Both services accept the same request shape and return the same response shape. For small requests on a warm service, the Rust version is measurably faster (single-digit microseconds per render vs. hundreds of microseconds through league/commonmark + PHP-FPM). For the SEN portfolio, the point isn't to deprecate the PHP one — it's to show the same contract filled twice, so readers can see what each language costs.

## Non-goals

- **Extension registries / plugins** — no Remark-style plugin system. If you need custom syntax, fork the crate.
- **Emoji shortcodes** — `:tada:` does not become 🎉. Do that in the consumer.
- **Heading ID uniqueness** — the slugifier is stateless, so two `# Foo` headings get the same slug. Callers that care (HTML anchors, ToC) should append `-1`, `-2`, … in their own code.
- **HTML sanitization beyond angle-bracket escaping** — `safe: true` does not run the output through a whitelist sanitizer. For defense in depth against XSS you should still set a strict `Content-Security-Policy` on the page that displays the rendered HTML.

## License

MIT. See `LICENSE`.

<!-- sen-publish:links -->
## Links

- 📝 記事: https://sen.ltd/portfolio/articles/markdown-render/
- 📝 dev.to: https://dev.to/sendotltd/a-10-mb-markdown-to-html-service-in-rust-with-pulldown-cmark-amd
<!-- /sen-publish:links -->
