//! Serving files of the selected project to the document pane.

use super::markdown::percent_decode;

/// The name of the asset handler. Requests to `/readme-file/<n>/<path>`
/// reach it; `<n>` changes with every load of the documents, so the web view never
/// serves an image of another project from its cache.
pub const ASSET_HANDLER: &str = "readme-file";

/// The URL prefix of the files for the documents loaded as number `n`.
pub fn asset_base(n: u64) -> String {
    format!("/{ASSET_HANDLER}/{n}")
}

/// The project-relative path a request URL path asks for, e.g.
/// `docs/shot.png` for `/readme-file/3/docs/shot.png`.
pub fn requested_file(uri_path: &str) -> Option<String> {
    let rest = uri_path
        .trim_start_matches('/')
        .strip_prefix(ASSET_HANDLER)?
        .strip_prefix('/')?;
    let (_n, path) = rest.split_once('/')?;
    let path = percent_decode(path);
    (!path.is_empty()).then_some(path)
}

/// The MIME type for a file name, by its extension.
pub fn mime_type(path: &str) -> &'static str {
    let extension = path
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}
