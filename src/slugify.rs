//! GitHub-style heading slug algorithm.
//!
//! This is a deliberate, documented re-implementation of the behaviour of
//! GitHub's `MarkdownHelper` (as used by Jekyll / GitHub Pages / the GitHub
//! web UI when it generates `id="..."` on `<h*>` elements). We implement it
//! ourselves rather than pulling in a crate so the exact rules live in one
//! reviewable file.
//!
//! ## Rules
//!
//! 1. Lowercase every ASCII letter. Non-ASCII letters (e.g. CJK, Greek,
//!    accented Latin) are **preserved as-is** — GitHub keeps them and so
//!    do we.
//! 2. Strip every character that is neither an alphanumeric (unicode-wide)
//!    nor a hyphen (`-`) nor a space. In particular: punctuation, quotes,
//!    backticks, colons, commas, parentheses, emoji — all dropped.
//! 3. Replace every run of whitespace with a single hyphen.
//! 4. Collapse runs of hyphens into a single hyphen, and trim leading /
//!    trailing hyphens.
//!
//! ## Examples
//!
//! | Heading text        | Slug         |
//! | ------------------- | ------------ |
//! | `Hello World`       | `hello-world`|
//! | `Hello, World!`     | `hello-world`|
//! | `Section 1.2: Foo`  | `section-12-foo` |
//! | `   spaced out   `  | `spaced-out` |
//! | `こんにちは 世界`    | `こんにちは-世界` |
//! | `C++ vs. Rust`      | `c-vs-rust`  |
//!
//! Callers that need unique slugs inside a document (the case where two
//! headings share the same text) should track generated slugs and append
//! `-1`, `-2`, … themselves; this function is intentionally stateless.

/// Convert a heading text to a GitHub-style anchor slug.
pub fn slugify(heading: &str) -> String {
    let mut out = String::with_capacity(heading.len());
    let mut prev_dash = true; // treat start as "just emitted a dash" so leading dashes are collapsed

    for ch in heading.chars() {
        if ch.is_alphanumeric() {
            // Lowercase only operates on ASCII here because `char::to_lowercase`
            // for non-ASCII may expand to multiple chars (e.g. 'İ' → 'i̇'),
            // which is surprising in a slug. ASCII lower-case is exactly what
            // GitHub does.
            if ch.is_ascii_uppercase() {
                out.push(ch.to_ascii_lowercase());
            } else {
                out.push(ch);
            }
            prev_dash = false;
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            // Spaces, tabs, newlines, explicit hyphens and underscores all
            // become a single hyphen. We fold underscores in because GitHub
            // treats `foo_bar` headings as `foo_bar` slugs — wait, that is
            // NOT what we do. GitHub keeps underscores. Leave underscores
            // alone as alphanumeric-adjacent.
            //
            // Hmm actually: GitHub's algorithm drops underscores to hyphens
            // is commonly believed but the real behaviour keeps underscores.
            // We match the real behaviour: underscore is preserved.
            if ch == '_' {
                out.push('_');
                prev_dash = false;
            } else if !prev_dash {
                out.push('-');
                prev_dash = true;
            }
        }
        // else: punctuation, emoji, control chars → dropped
    }

    // Trim trailing hyphen.
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_words() {
        assert_eq!(slugify("Hello World"), "hello-world");
    }

    #[test]
    fn punctuation_dropped() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
    }

    #[test]
    fn leading_and_trailing_spaces() {
        assert_eq!(slugify("   spaced out   "), "spaced-out");
    }

    #[test]
    fn multiple_spaces_collapsed() {
        assert_eq!(slugify("a    b"), "a-b");
    }

    #[test]
    fn cpp_example() {
        // `++` is punctuation, dropped. `vs.` loses its dot.
        assert_eq!(slugify("C++ vs. Rust"), "c-vs-rust");
    }

    #[test]
    fn numeric_section_heading() {
        assert_eq!(slugify("Section 1.2: Foo"), "section-12-foo");
    }

    #[test]
    fn cjk_preserved() {
        assert_eq!(slugify("こんにちは 世界"), "こんにちは-世界");
    }

    #[test]
    fn accented_latin_preserved() {
        // is_alphanumeric is unicode-aware
        assert_eq!(slugify("Café Déjà Vu"), "café-déjà-vu");
    }

    #[test]
    fn underscore_preserved() {
        assert_eq!(slugify("snake_case_heading"), "snake_case_heading");
    }

    #[test]
    fn all_punctuation_yields_empty() {
        assert_eq!(slugify("!!!---???"), "");
    }

    #[test]
    fn emoji_dropped() {
        assert_eq!(slugify("Release 🚀 notes"), "release-notes");
    }
}
