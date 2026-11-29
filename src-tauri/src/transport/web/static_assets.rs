use std::path::{Path, PathBuf};

const DEVELOPMENT_WEB_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/web-ui/dist");

pub enum WebUiSource {
    Directory(PathBuf),
    Embedded,
}

/// Disk assets win only when `--web-root` is set or the binary has no embedded UI.
/// An `embed-web-ui` build serves the compiled assets unless a directory is forced.
pub fn resolve_web_ui(explicit_root: Option<&Path>) -> Result<WebUiSource, String> {
    if let Some(root) = explicit_root {
        return validate_web_root(root)
            .map(WebUiSource::Directory)
            .map_err(|error| {
                format!("Invalid Web UI asset directory {}: {error}", root.display())
            });
    }
    if embedded_assets_available() {
        return Ok(WebUiSource::Embedded);
    }
    resolve_web_root(None).map(WebUiSource::Directory)
}

pub fn resolve_web_root(explicit_root: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(root) = explicit_root {
        return validate_web_root(root).map_err(|error| {
            format!("Invalid Web UI asset directory {}: {error}", root.display())
        });
    }

    let executable = std::env::current_exe()
        .map_err(|error| format!("Failed to locate the Tabularis executable: {error}"))?;
    let candidates = candidate_web_roots(&executable, Path::new(DEVELOPMENT_WEB_ROOT));

    for candidate in &candidates {
        if let Ok(root) = validate_web_root(candidate) {
            return Ok(root);
        }
    }

    let searched = candidates
        .iter()
        .map(|candidate| candidate.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "Web UI assets were not found. Expected index.html in one of: {searched}. Build @tabularis/web-ui or pass --web-root."
    ))
}

pub(crate) fn candidate_web_roots(executable: &Path, development_root: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(executable_dir) = executable.parent() {
        // Windows portable and installed bundles keep resources beside the binary.
        candidates.push(executable_dir.join("web-ui"));

        if let Some(installation_root) = executable_dir.parent() {
            // macOS: Tabularis.app/Contents/MacOS -> Contents/Resources/web-ui.
            candidates.push(installation_root.join("Resources/web-ui"));
            // Linux packages: /usr/bin -> /usr/lib/tabularis/web-ui.
            candidates.push(installation_root.join("lib/tabularis/web-ui"));
        }
    }

    candidates.push(development_root.to_path_buf());
    candidates.dedup();
    candidates
}

fn validate_web_root(root: &Path) -> Result<PathBuf, String> {
    if !root.is_dir() {
        return Err("the path is not a directory".to_string());
    }
    if !root.join("index.html").is_file() {
        return Err("index.html is missing".to_string());
    }

    root.canonicalize()
        .map_err(|error| format!("failed to resolve the directory: {error}"))
}

pub fn embedded_index_html() -> Option<String> {
    #[cfg(feature = "embed-web-ui")]
    {
        EmbeddedWebUi::get("index.html")
            .map(|file| String::from_utf8_lossy(file.data.as_ref()).into_owned())
    }
    #[cfg(not(feature = "embed-web-ui"))]
    {
        None
    }
}

pub fn embedded_assets_available() -> bool {
    #[cfg(feature = "embed-web-ui")]
    {
        EmbeddedWebUi::get("index.html").is_some()
    }
    #[cfg(not(feature = "embed-web-ui"))]
    {
        false
    }
}

#[cfg(feature = "embed-web-ui")]
#[derive(rust_embed::RustEmbed)]
#[folder = "../packages/web-ui/dist"]
struct EmbeddedWebUi;

pub fn embedded_response(path: &str) -> axum::response::Response {
    use axum::response::IntoResponse;
    #[cfg(feature = "embed-web-ui")]
    {
        use axum::http::header::CACHE_CONTROL;
        use axum::http::{HeaderValue, StatusCode};

        let requested = path.trim_start_matches('/');
        let lookup = if requested.is_empty() {
            "index.html"
        } else {
            requested
        };
        if let Some(file) = EmbeddedWebUi::get(lookup) {
            return asset_response(lookup, file.data.as_ref());
        }
        let spa = !lookup.starts_with("api/") && !lookup.contains('.');
        if spa {
            if let Some(index) = EmbeddedWebUi::get("index.html") {
                return asset_response("index.html", index.data.as_ref());
            }
        }
        let mut response = StatusCode::NOT_FOUND.into_response();
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        response
    }
    #[cfg(not(feature = "embed-web-ui"))]
    {
        let _ = path;
        axum::http::StatusCode::NOT_FOUND.into_response()
    }
}

#[cfg(feature = "embed-web-ui")]
fn asset_response(path: &str, bytes: &[u8]) -> axum::response::Response {
    use axum::body::Body;
    use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
    use axum::http::HeaderValue;
    let mut response = axum::response::Response::new(Body::from(bytes.to_vec()));
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static(content_type_for(path)),
    );
    response.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    response
}

#[cfg(feature = "embed-web-ui")]
fn content_type_for(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("map") => "application/json",
        Some("wasm") => "application/wasm",
        Some("txt") => "text/plain; charset=utf-8",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}
