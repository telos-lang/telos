//! Safe static asset serving for the prebuilt `apps/telos-system/dist` SPA.

use http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, SET_COOKIE, X_CONTENT_TYPE_OPTIONS,
};
use http::{HeaderValue, Method, Response, StatusCode};
use http_body_util::Full;
use bytes::Bytes;
use std::path::{Component, Path, PathBuf};

/// Discovers the prebuilt UI distribution directory using explicit path, env, or repo-relative fallback.
pub fn locate_dist_dir(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit
        && path.join("index.html").is_file()
    {
        return path.canonicalize().ok();
    }
    if let Some(env_dir) = std::env::var_os("TELOS_SYSTEM_UI_DIST") {
        let p = PathBuf::from(env_dir);
        if p.join("index.html").is_file() {
            return p.canonicalize().ok();
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            let candidate = ancestor.join("apps/telos-system/dist");
            if candidate.join("index.html").is_file() {
                return candidate.canonicalize().ok();
            }
        }
    }
    None
}

/// Serves GET/HEAD static files strictly confined within `dist_root`, with SPA fallback for HTML routes.
pub fn serve_static_asset(
    dist_root: Option<&Path>,
    method: &Method,
    raw_path: &str,
    auth_cookie_header: &str,
) -> Option<Response<Full<Bytes>>> {
    if method != Method::GET && method != Method::HEAD {
        return None;
    }
    // Never fall through `/_telos/system/v1/*` to SPA assets.
    if raw_path.starts_with("/_telos/system/v1") {
        return None;
    }
    let trimmed = raw_path.trim_start_matches('/');
    let Some(rel) = sanitize_relative_path(trimmed) else {
        return Some(plain_not_found());
    };
    let Some(canonical_root) = dist_root.and_then(|root| root.canonicalize().ok()) else {
        return None;
    };

    let target = if rel.as_os_str().is_empty() {
        canonical_root.join("index.html")
    } else {
        let direct = canonical_root.join(&rel);
        if let Ok(canonical) = direct.canonicalize()
            && canonical.starts_with(&canonical_root)
            && canonical.is_file()
        {
            canonical
        } else if trimmed.contains('.') {
            // Explicit file extension request that does not exist must 404, not return HTML.
            return Some(plain_not_found());
        } else {
            canonical_root.join("index.html")
        }
    };

    let Ok(canonical_target) = target.canonicalize() else {
        return Some(plain_not_found());
    };
    if !canonical_target.starts_with(&canonical_root) || !canonical_target.is_file() {
        return Some(plain_not_found());
    }

    let bytes = std::fs::read(&canonical_target).ok()?;
    let content_type = media_type_for_path(&canonical_target);
    let is_html = content_type.starts_with("text/html");

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, HeaderValue::from_static(content_type))
        .header(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));

    if is_html {
        builder = builder
            .header(CACHE_CONTROL, HeaderValue::from_static("no-store"))
            .header(
                CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(
                    "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
                ),
            );
        if let Ok(cookie) = HeaderValue::from_str(auth_cookie_header) {
            builder = builder.header(SET_COOKIE, cookie);
        }
    }

    let body = if method == Method::HEAD {
        Bytes::new()
    } else {
        Bytes::from(bytes)
    };
    builder.body(Full::new(body)).ok()
}

fn sanitize_relative_path(raw: &str) -> Option<PathBuf> {
    if raw.contains('\\') || raw.contains('\0') {
        return None;
    }
    // Reject encoded traversal segments before path joining.
    let lower = raw.to_ascii_lowercase();
    if lower.contains("%2e") || lower.contains("%2f") || lower.contains("%5c") {
        return None;
    }
    let mut out = PathBuf::new();
    for component in Path::new(raw).components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

fn plain_not_found() -> Response<Full<Bytes>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"))
        .header(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
        .body(Full::new(Bytes::from_static(b"Not Found")))
        .expect("static 404 response")
}

fn media_type_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => "application/octet-stream",
    }
}
