//! Markdown → HTML rendering built on top of `pulldown-cmark`.
//!
//! Everything in this module is pure: no async, no HTTP, no globals. A
//! caller passes `(markdown, RenderOptions)` and gets back a `Rendered`
//! struct. That keeps all the content decisions testable without the
//! axum layer.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

use crate::slugify::slugify;

/// Markdown flavour. Keep the enum small — we support exactly two so the
/// API contract is obvious to consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Flavor {
    /// CommonMark 0.31 (the pulldown-cmark default).
    #[default]
    Commonmark,
    /// CommonMark + GitHub Flavored Markdown extensions: tables, task
    /// lists, strikethrough, autolinks, footnotes.
    Gfm,
}

/// Options for a single render call.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    pub flavor: Flavor,
    /// When `true` (the default), any `<…>` sequences in the source are
    /// escaped *before* parsing, so raw HTML blocks are rendered as text
    /// rather than passed through. See the module docs for the rationale.
    pub safe: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            flavor: Flavor::default(),
            safe: true,
        }
    }
}

/// A rendered heading, with the level, visible text, and anchor slug.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    pub anchor: String,
}

/// Full render result.
#[derive(Debug, Clone, Serialize)]
pub struct Rendered {
    pub html: String,
    pub word_count: usize,
    pub headings: Vec<Heading>,
}

/// Render `markdown` under `opts`. Single pass over the event stream: we
/// collect headings, count words, and emit HTML in one walk so we don't
/// parse the source twice.
pub fn render(markdown: &str, opts: RenderOptions) -> Rendered {
    // Safe mode: pre-escape `<` and `>` so pulldown-cmark sees them as text.
    // This avoids shipping `ammonia` (which pulls in html5ever, ~1 MB of
    // extra binary) for what is ultimately a two-character substitution.
    // The tradeoff is documented in the README: it is the strictest form
    // of "no raw HTML", and users that need WYSIWYG-style HTML passthrough
    // should flip `safe` to `false` and sanitize on their own.
    let owned;
    let source: &str = if opts.safe {
        owned = escape_html_angle_brackets(markdown);
        &owned
    } else {
        markdown
    };

    let mut cmark_opts = Options::empty();
    if matches!(opts.flavor, Flavor::Gfm) {
        cmark_opts.insert(Options::ENABLE_TABLES);
        cmark_opts.insert(Options::ENABLE_TASKLISTS);
        cmark_opts.insert(Options::ENABLE_STRIKETHROUGH);
        cmark_opts.insert(Options::ENABLE_FOOTNOTES);
    }

    let parser = Parser::new_ext(source, cmark_opts);

    // We want to (a) emit HTML, (b) harvest headings with their full
    // visible text, and (c) count words. pulldown-cmark gives us an
    // iterator of events; we walk it once, tee events into an inner
    // vector so we can re-feed them to the HTML writer, and track state
    // as we go.
    let mut events: Vec<Event> = Vec::new();
    let mut headings: Vec<Heading> = Vec::new();
    let mut word_count: usize = 0;

    // Heading collection state machine.
    let mut in_heading: Option<u8> = None;
    let mut heading_buf: String = String::new();

    for event in parser {
        match &event {
            Event::Start(Tag::Heading { level, .. }) => {
                in_heading = Some(level_to_u8(*level));
                heading_buf.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(level) = in_heading.take() {
                    let text = heading_buf.trim().to_string();
                    let anchor = slugify(&text);
                    headings.push(Heading {
                        level,
                        text,
                        anchor,
                    });
                }
            }
            Event::Text(t) | Event::Code(t) => {
                word_count += count_words(t);
                if in_heading.is_some() {
                    heading_buf.push_str(t);
                }
            }
            _ => {}
        }
        events.push(event);
    }

    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());

    Rendered {
        html,
        word_count,
        headings,
    }
}

/// Count whitespace-separated words in a text chunk.
fn count_words(s: &str) -> usize {
    s.split_whitespace().count()
}

/// Pre-escape `<` and `>` so raw HTML sequences never reach the parser.
/// We deliberately do NOT escape `&`, `"`, `'` because doing so would
/// corrupt things like `&amp;` inside plain markdown text — pulldown-cmark
/// handles those correctly when emitting HTML.
fn escape_html_angle_brackets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}

fn level_to_u8(l: HeadingLevel) -> u8 {
    match l {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commonmark() -> RenderOptions {
        RenderOptions::default()
    }

    fn gfm() -> RenderOptions {
        RenderOptions {
            flavor: Flavor::Gfm,
            safe: true,
        }
    }

    #[test]
    fn basic_markdown_renders() {
        let r = render("# Hello\n\nWorld.", commonmark());
        assert!(r.html.contains("<h1>Hello</h1>"));
        assert!(r.html.contains("<p>World.</p>"));
    }

    #[test]
    fn headings_are_extracted_with_anchors() {
        let r = render(
            "# Getting Started\n\n## Installation\n\n### From Source",
            commonmark(),
        );
        assert_eq!(r.headings.len(), 3);
        assert_eq!(r.headings[0].level, 1);
        assert_eq!(r.headings[0].text, "Getting Started");
        assert_eq!(r.headings[0].anchor, "getting-started");
        assert_eq!(r.headings[1].anchor, "installation");
        assert_eq!(r.headings[2].anchor, "from-source");
    }

    #[test]
    fn headings_with_inline_code_and_emphasis() {
        let r = render("# Using **bold** and `code`", commonmark());
        assert_eq!(r.headings[0].text, "Using bold and code");
        assert_eq!(r.headings[0].anchor, "using-bold-and-code");
    }

    #[test]
    fn word_count_matches_text() {
        let r = render("# Title\n\nOne two three four.", commonmark());
        // "Title" + "One two three four." = 5 words
        assert_eq!(r.word_count, 5);
    }

    #[test]
    fn safe_mode_escapes_raw_script() {
        let r = render("<script>alert(1)</script>", commonmark());
        assert!(r.html.contains("&lt;script&gt;"));
        assert!(!r.html.contains("<script>"));
    }

    #[test]
    fn unsafe_mode_allows_raw_html() {
        let r = render(
            "<div class=\"box\">hi</div>",
            RenderOptions {
                flavor: Flavor::Commonmark,
                safe: false,
            },
        );
        assert!(r.html.contains("<div class=\"box\">"));
    }

    #[test]
    fn gfm_tables_render() {
        let md = "\
| Name | Value |
|------|-------|
| a    | 1     |
| b    | 2     |
";
        let r = render(md, gfm());
        assert!(r.html.contains("<table>"));
        assert!(r.html.contains("<th>Name</th>"));
        assert!(r.html.contains("<td>a</td>"));
    }

    #[test]
    fn gfm_task_lists_render() {
        let md = "- [x] done\n- [ ] todo\n";
        let r = render(md, gfm());
        assert!(r.html.contains("type=\"checkbox\""));
        assert!(r.html.contains("checked=\"\""));
    }

    #[test]
    fn gfm_strikethrough() {
        let r = render("this ~~crossed~~ out", gfm());
        assert!(r.html.contains("<del>crossed</del>"));
    }

    #[test]
    fn commonmark_angle_autolink_unsafe() {
        // CommonMark `<url>` autolinks collide with `safe: true` — the
        // pre-escape turns `<` into `&lt;`, so the parser never sees the
        // angle-bracket autolink syntax. Users who want autolinks must
        // either pass plain URLs through an explicit `[text](url)` link,
        // or disable safe mode. We document that tradeoff in the README.
        let r = render(
            "see <https://example.com> for details",
            RenderOptions {
                flavor: Flavor::Commonmark,
                safe: false,
            },
        );
        assert!(r.html.contains("href=\"https://example.com\""));
    }

    #[test]
    fn explicit_link_syntax_works_in_safe_mode() {
        // `[text](url)` works regardless of safe mode because it doesn't
        // rely on angle brackets.
        let r = render("see [example](https://example.com)", commonmark());
        assert!(r.html.contains("href=\"https://example.com\""));
    }

    #[test]
    fn commonmark_does_not_enable_tables() {
        let md = "| a | b |\n|---|---|\n| 1 | 2 |\n";
        let r = render(md, commonmark());
        // Without table support, this is rendered as paragraphs.
        assert!(!r.html.contains("<table>"));
    }

    #[test]
    fn empty_input_renders_empty_html() {
        let r = render("", commonmark());
        assert_eq!(r.html, "");
        assert_eq!(r.word_count, 0);
        assert_eq!(r.headings.len(), 0);
    }

    #[test]
    fn duplicate_headings_get_duplicate_anchors() {
        // We are intentionally stateless: same text → same slug. Callers
        // that need per-document uniqueness layer that on top.
        let r = render("# Foo\n\n# Foo\n", commonmark());
        assert_eq!(r.headings.len(), 2);
        assert_eq!(r.headings[0].anchor, r.headings[1].anchor);
    }

    #[test]
    fn heading_with_cjk_text() {
        let r = render("# こんにちは 世界", commonmark());
        assert_eq!(r.headings[0].anchor, "こんにちは-世界");
    }
}
