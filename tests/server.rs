//! Test router Axum: penyajian statis, `/healthz`, header keamanan, 404, traversal.

use std::fs;

use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use http_body_util::BodyExt;
use prestasi_inovasi_personal::build_router;
use tempfile::TempDir;
use tower::ServiceExt;

const SECURITY_HEADERS: [&str; 6] = [
    "x-content-type-options",
    "x-frame-options",
    "referrer-policy",
    "permissions-policy",
    "content-security-policy",
    "cross-origin-opener-policy",
];

fn fixture() -> (TempDir, axum::Router) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    fs::write(root.join("index.html"), "<h1>Beranda</h1>").unwrap();
    fs::write(root.join("404.html"), "<h1>Halaman tidak ada</h1>").unwrap();
    fs::create_dir_all(root.join("inovasi/simdasi-kcda")).unwrap();
    fs::write(
        root.join("inovasi/simdasi-kcda/index.html"),
        "<h1>Simdasi KCDA</h1>",
    )
    .unwrap();
    fs::create_dir_all(root.join("css")).unwrap();
    fs::write(root.join("css/style.css"), "body{color:#12261f}").unwrap();
    fs::write(
        root.join("favicon.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    )
    .unwrap();
    fs::create_dir_all(root.join("bukti-dukung-prestasi")).unwrap();
    fs::write(
        root.join("bukti-dukung-prestasi/contoh.pdf"),
        b"%PDF-1.4\n%contoh\n",
    )
    .unwrap();

    // Berkas di luar direktori statis tidak boleh bisa diakses.
    fs::write(
        dir.path().parent().unwrap().join("secret-outside.txt"),
        "rahasia",
    )
    .ok();

    let router = build_router(dir.path().to_path_buf(), "test-1.0.0");
    (dir, router)
}

async fn get(router: &axum::Router, uri: &str) -> axum::response::Response {
    router
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("oneshot")
}

async fn body_text(response: axum::response::Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn healthz_mengembalikan_json_ok() {
    let (_dir, router) = fixture();
    let response = get(&router, "/healthz").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/json; charset=utf-8"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
    let body = body_text(response).await;
    assert!(body.contains("\"status\":\"ok\""));
    assert!(body.contains("\"service\":\"prestasi-inovasi-personal\""));
    assert!(body.contains("\"version\":\"test-1.0.0\""));
}

#[tokio::test]
async fn beranda_dan_halaman_detail_disajikan_dengan_header_keamanan() {
    let (_dir, router) = fixture();

    for (uri, expected) in [
        ("/", "<h1>Beranda</h1>"),
        ("/inovasi/simdasi-kcda/", "<h1>Simdasi KCDA</h1>"),
        ("/inovasi/simdasi-kcda", "<h1>Simdasi KCDA</h1>"),
    ] {
        let response = get(&router, uri).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8",
            "{uri}"
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-cache"
        );
        for name in SECURITY_HEADERS {
            assert!(
                response.headers().get(name).is_some(),
                "{uri}: header {name} hilang"
            );
        }
        let csp = response
            .headers()
            .get("content-security-policy")
            .unwrap()
            .to_str()
            .unwrap();
        assert!(csp.contains("default-src 'self'"));
        assert!(csp.contains("frame-ancestors 'none'"));
        assert_eq!(
            response.headers().get("x-frame-options").unwrap(),
            "DENY",
            "{uri}: halaman HTML tidak boleh di-frame"
        );

        let body = body_text(response).await;
        assert!(body.contains(expected), "{uri}: isi tidak sesuai");
    }
}

#[tokio::test]
async fn aset_statis_punya_content_type_dan_cache() {
    let (_dir, router) = fixture();

    for (uri, content_type, expected_prefix) in [
        ("/css/style.css", "text/css; charset=utf-8", "body{"),
        ("/favicon.svg", "image/svg+xml", "<svg"),
    ] {
        let response = get(&router, uri).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            content_type
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=3600"
        );
        let body = body_text(response).await;
        assert!(body.starts_with(expected_prefix), "{uri}: isi salah");
    }
}

#[tokio::test]
async fn pdf_dapat_dipratinjau_inline_dari_origin_sendiri() {
    let (_dir, router) = fixture();
    let response = get(&router, "/bukti-dukung-prestasi/contoh.pdf").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/pdf"
    );
    assert_eq!(
        response.headers().get("x-frame-options").unwrap(),
        "SAMEORIGIN"
    );
    assert_eq!(
        response.headers().get("content-security-policy").unwrap(),
        "frame-ancestors 'self'"
    );
    let disposition = response
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(disposition.starts_with("inline;"));
    assert!(disposition.contains("contoh.pdf"));
    assert_eq!(
        response.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );

    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(body.starts_with(b"%PDF-1.4"));
}

#[tokio::test]
async fn domain_lama_dialihkan_301_ke_domain_baru() {
    let (_dir, router) = fixture();
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/inovasi/?dari=lama")
                .header(header::HOST, "m-inovasi-bps.hgteop.easypanel.host")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        response.headers().get(header::LOCATION).unwrap(),
        "https://m-prestasi-inovasi-personal.hgteop.easypanel.host/inovasi/?dari=lama"
    );

    // Host kanonik tidak dialihkan.
    let response = router
        .oneshot(
            Request::builder()
                .uri("/")
                .header(
                    header::HOST,
                    "m-prestasi-inovasi-personal.hgteop.easypanel.host",
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn rute_tidak_dikenal_mengembalikan_404_kustom() {
    let (_dir, router) = fixture();
    let response = get(&router, "/tidak-ada/").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "text/html; charset=utf-8"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
    for name in SECURITY_HEADERS {
        assert!(
            response.headers().get(name).is_some(),
            "header {name} hilang"
        );
    }
    let body = body_text(response).await;
    assert!(body.contains("Halaman tidak ada"));
}

#[tokio::test]
async fn path_traversal_ditolak() {
    let (_dir, router) = fixture();

    for uri in [
        "/../Cargo.toml",
        "/%2e%2e/Cargo.toml",
        "/inovasi/../../secret-outside.txt",
        "/..%5cCargo.toml",
        "/css/..%2f..%2fCargo.toml",
        "/C:%5cWindows%5cwin.ini",
    ] {
        let response = get(&router, uri).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri} harus 404");
        let body = body_text(response).await;
        assert!(!body.contains("rahasia"), "{uri}: isi berkas luar bocor");
        assert!(!body.contains("[package]"), "{uri}: Cargo.toml bocor");
    }
}

#[tokio::test]
async fn metode_selain_get_head_ditolak_405() {
    let (_dir, router) = fixture();
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(response.headers().get(header::ALLOW).unwrap(), "GET, HEAD");
    assert!(response.headers().get("content-security-policy").is_some());
}

#[tokio::test]
async fn head_mengembalikan_header_tanpa_body() {
    let (_dir, router) = fixture();
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("HEAD")
                .uri("/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_LENGTH)
            .unwrap()
            .to_str()
            .unwrap(),
        "<h1>Beranda</h1>".len().to_string()
    );
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(body.is_empty(), "HEAD tidak boleh mengirim body");
}

#[tokio::test]
async fn respons_dikompresi_gzip_bila_diminta() {
    let dir = tempfile::tempdir().unwrap();
    let large = "kalimat berulang untuk memicu kompresi gzip. ".repeat(200);
    fs::write(dir.path().join("index.html"), &large).unwrap();
    let router = build_router(dir.path().to_path_buf(), "test");
    let response = router
        .oneshot(
            Request::builder()
                .uri("/")
                .header(header::ACCEPT_ENCODING, "gzip")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_ENCODING).unwrap(),
        "gzip"
    );
}
