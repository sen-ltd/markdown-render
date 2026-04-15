pub mod app;
pub mod error;
pub mod logging;
pub mod renderer;
pub mod routes;
pub mod slugify;

/// Version string for pulldown-cmark as declared in Cargo.toml. Kept as a
/// small constant so `/health` can report it without pulling in a build-
/// script just to read the workspace lockfile at runtime.
pub const PULLDOWN_CMARK_VERSION: &str = "0.12";
