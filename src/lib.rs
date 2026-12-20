//! Server HTTP untuk situs Prestasi & Inovasi M. Yais.
//!
//! Menyajikan hasil build Zola (`STATIC_DIR`) sebagai situs statis, dengan
//! `/healthz`, header keamanan, redirect domain lama, dan halaman 404 kustom.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use percent_encoding::percent_decode_str;
use tower_http::compression::CompressionLayer;

/// Kebijakan CSP: tanpa inline script/style; font dari Google Fonts.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data:; \
style-src 'self' https://fonts.googleapis.com; font-src https://fonts.gstatic.com; \
script-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; \
form-action 'self'; frame-ancestors 'none'";

const SERVICE_NAME: &str = "prestasi-inovasi-personal";
const CANONICAL_HOST: &str = "m-prestasi-inovasi-personal.hgteop.easypanel.host";
const LEGACY_HOST: &str = "m-inovasi-bps.hgteop.easypanel.host";
/// Untuk berkas PDF: hanya framing same-origin yang diizinkan (pratinjau inline).
const PDF_CONTENT_SECURITY_POLICY: &str = "frame-ancestors 'self'";

#[derive(Clone)]
struct AppState {
    static_dir: Arc<PathBuf>,
    version: Arc<str>,
}

/// Bangun router aplikasi: `/healthz` + penyaji berkas statis.
pub fn build_router(static_dir: impl Into<PathBuf>, version: &str) -> Router {
    let state = AppState {
        static_dir: Arc::new(static_dir.into()),
        version: Arc::from(version),
    };

    Router::new()
        .route("/healthz", get(healthz))
        .fallback(serve_static)
        .with_state(state)
        .layer(CompressionLayer::new())
}

async fn healthz(State(state): State<AppState>) -> Response {
    let version = state.version.replace(['\\', '"'], "");
    let body = format!(r#"{{"status":"ok","service":"{SERVICE_NAME}","version":"{version}"}}"#);

    let mut response = Response::new(Body::from(body));
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    apply_security_headers(headers);
    response
}

async fn serve_static(State(state): State<AppState>, request: Request<Body>) -> Response {
    let method = request.method().clone();
    if method == Method::GET || method == Method::HEAD {
        if let Some(response) = legacy_host_redirect(request.headers(), request.uri()) {
            return response;
        }
    }

    if method != Method::GET && method != Method::HEAD {
        let mut response = (StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed").into_response();
        response
            .headers_mut()
            .insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
        apply_security_headers(response.headers_mut());
        return response;
    }

    let head_only = method == Method::HEAD;

    if let Some(file) = resolve_path(&state.static_dir, request.uri().path()).await {
        if let Some(response) = file_response(&file, head_only).await {
            return response;
        }
    }

    not_found_response(&state.static_dir, head_only).await
}

/// Alihkan permintaan dari domain lama ke domain kanonik dengan path yang sama.
fn legacy_host_redirect(headers: &HeaderMap, uri: &axum::http::Uri) -> Option<Response> {
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .or_else(|| {
            headers
                .get("x-forwarded-host")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.split(',').next())
        })?
        .trim()
        .to_ascii_lowercase();

    if host != LEGACY_HOST && !host.starts_with(&format!("{LEGACY_HOST}:")) {
        return None;
    }

    let path_and_query = uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or("/");
    let location = format!("https://{CANONICAL_HOST}{path_and_query}");
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::MOVED_PERMANENTLY;
    let response_headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(&location) {
        response_headers.insert(header::LOCATION, value);
    }
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    apply_security_headers(response_headers);
    Some(response)
}

/// Pisahkan path URL menjadi segmen aman. Menolak `..`, backslash, NUL, dan `:`.
fn safe_segments(raw_path: &str) -> Option<Vec<String>> {
    let decoded = percent_decode_str(raw_path).decode_utf8().ok()?;
    let mut segments = Vec::new();

    for segment in decoded.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".."
            || segment.contains('\\')
            || segment.contains('\0')
            || segment.contains(':')
        {
            return None;
        }
        segments.push(segment.to_string());
    }

    Some(segments)
}

/// Petakan path URL ke berkas di dalam `root` (direktori → `index.html`).
async fn resolve_path(root: &Path, raw_path: &str) -> Option<PathBuf> {
    let segments = safe_segments(raw_path)?;

    let mut candidate = root.to_path_buf();
    for segment in &segments {
        candidate.push(segment);
    }

    let metadata = tokio::fs::metadata(&candidate).await.ok()?;
    if metadata.is_dir() {
        let index = candidate.join("index.html");
        if tokio::fs::metadata(&index)
            .await
            .map(|meta| meta.is_file())
            .unwrap_or(false)
        {
            return Some(index);
        }
        return None;
    }

    metadata.is_file().then_some(candidate)
}

fn content_type_for(path: &Path) -> String {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8".to_string(),
        "css" => "text/css; charset=utf-8".to_string(),
        "js" | "mjs" => "text/javascript; charset=utf-8".to_string(),
        "json" => "application/json; charset=utf-8".to_string(),
        "xml" => "application/xml; charset=utf-8".to_string(),
        "txt" => "text/plain; charset=utf-8".to_string(),
        "svg" => "image/svg+xml".to_string(),
        "pdf" => "application/pdf".to_string(),
        "png" => "image/png".to_string(),
        "jpg" | "jpeg" => "image/jpeg".to_string(),
        "webp" => "image/webp".to_string(),
        "ico" => "image/x-icon".to_string(),
        "woff2" => "font/woff2".to_string(),
        _ => mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string(),
    }
}

async fn file_response(file: &Path, head_only: bool) -> Option<Response> {
    let bytes = tokio::fs::read(file).await.ok()?;
    let is_html = file
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("html"))
        .unwrap_or(false);
    let is_pdf = file
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);

    let length = bytes.len();
    let body = if head_only {
        Body::empty()
    } else {
        Body::from(bytes)
    };

    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::OK;

    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(&content_type_for(file)) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    if let Ok(value) = HeaderValue::from_str(&length.to_string()) {
        headers.insert(header::CONTENT_LENGTH, value);
    }
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if is_html {
            "no-cache"
        } else {
            "public, max-age=3600"
        }),
    );
    apply_security_headers(headers);

    if is_pdf {
        headers.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(PDF_CONTENT_SECURITY_POLICY),
        );
        let filename = file
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("bukti-dukung.pdf")
            .replace(['"', '\\', '\r', '\n'], "");
        if let Ok(value) = HeaderValue::from_str(&format!("inline; filename=\"{filename}\"")) {
            headers.insert(header::CONTENT_DISPOSITION, value);
        }
    }

    Some(response)
}

async fn not_found_response(static_dir: &Path, head_only: bool) -> Response {
    let page = static_dir.join("404.html");
    let body = if head_only {
        Body::empty()
    } else {
        match tokio::fs::read(&page).await {
            Ok(bytes) => Body::from(bytes),
            Err(_) => Body::from("404 Not Found"),
        }
    };

    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::NOT_FOUND;

    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    apply_security_headers(headers);
    response
}

fn apply_security_headers(headers: &mut HeaderMap) {
    let static_headers: [(&'static str, &'static str); 6] = [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=()",
        ),
        ("content-security-policy", CONTENT_SECURITY_POLICY),
        ("cross-origin-opener-policy", "same-origin"),
    ];

    for (name, value) in static_headers {
        headers.insert(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        );
    }
}
