//! Embedded frontend distribution and SPA fallback. Original component C-006.
//!
//! The built frontend bundle is product data. This module embeds the same
//! files as the original `public/` directory and resolves paths with the same
//! static-then-index fallback.

use include_dir::{include_dir, Dir};

static PUBLIC: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/public");

/// Returns the MIME type used by express.static for a file extension.
pub fn content_type(path: &str) -> &'static str {
    let extension = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match extension.as_str() {
        "html" => "text/html; charset=UTF-8",
        "js" | "mjs" => "application/javascript; charset=UTF-8",
        "css" => "text/css; charset=UTF-8",
        "json" => "application/json; charset=UTF-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        "txt" => "text/plain; charset=UTF-8",
        _ => "application/octet-stream",
    }
}

/// Resolves a request path to response bytes and its content type.
///
/// An existing static file wins. Any other path receives `index.html`, which
/// reproduces the original single-page application rewrite.
pub fn resolve(path: &str) -> (&'static [u8], &'static str) {
    let relative = path.trim_start_matches('/');
    if !relative.is_empty() && !relative.contains("..") {
        if let Some(file) = PUBLIC.get_file(relative) {
            return (file.contents(), content_type(relative));
        }
    }
    if let Some(index) = PUBLIC.get_file("index.html") {
        return (index.contents(), content_type("index.html"));
    }
    (b"", "text/plain; charset=utf-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_index_for_spa_paths() {
        let (body, content) = resolve("/projects");
        assert_eq!(content, "text/html; charset=UTF-8");
        assert!(!body.is_empty());
        assert_eq!(body, resolve("/").0);
    }

    #[test]
    fn resolves_embedded_asset() {
        let (body, content) = resolve("/favicon.svg");
        assert_eq!(content, "image/svg+xml");
        assert!(!body.is_empty());
    }
}
