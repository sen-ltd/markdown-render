//! Extra slugify-only tests that live alongside the integration suite so
//! the exact heading-anchor rules are searchable in one place.

use markdown_render::slugify::slugify;

#[test]
fn slugify_basic() {
    assert_eq!(slugify("Hello World"), "hello-world");
}

#[test]
fn slugify_section_with_number() {
    assert_eq!(slugify("1. Introduction"), "1-introduction");
}

#[test]
fn slugify_parens_and_colons_dropped() {
    assert_eq!(slugify("Using (safe) mode: escaping"), "using-safe-mode-escaping");
}

#[test]
fn slugify_only_spaces_and_punct() {
    assert_eq!(slugify(" .,!? "), "");
}

#[test]
fn slugify_preserves_single_underscore() {
    assert_eq!(slugify("foo_bar"), "foo_bar");
}
