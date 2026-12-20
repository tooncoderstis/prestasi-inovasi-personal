//! Verifikasi situs statis hasil `zola build` — setiap halaman, tautan, dan galeri.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use scraper::{ElementRef, Html, Selector};

const SLUGS: [(&str, &str); 3] = [
    (
        "simdasi-kcda",
        "https://kcda.aasa.web.id/",
    ),
    (
        "datvisualizer",
        "https://datvisualizer.aasa.web.id/",
    ),
    (
        "pss-bengkulu-tengah",
        "https://pss-crash-course.aasa.web.id/",
    ),
];

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn zola_bin() -> PathBuf {
    if let Ok(path) = std::env::var("ZOLA_BIN") {
        return PathBuf::from(path);
    }
    let local = manifest_dir().join(".tools/zola/zola.exe");
    if local.is_file() {
        return local;
    }
    let local_unix = manifest_dir().join(".tools/zola/zola");
    if local_unix.is_file() {
        return local_unix;
    }
    PathBuf::from("zola")
}

/// Bangun situs ke direktori sementara dan kembalikan path output-nya.
fn build_site() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().expect("gagal membuat direktori sementara");
    let out = tmp.path().join("public");
    let status = Command::new(zola_bin())
        .arg("build")
        .arg("--output-dir")
        .arg(&out)
        .current_dir(manifest_dir())
        .status()
        .expect("gagal menjalankan zola; set ZOLA_BIN atau sediakan .tools/zola");
    assert!(status.success(), "zola build gagal: {status}");
    (tmp, out)
}

fn read_page(out: &Path, rel: &str) -> Html {
    let path = out.join(rel);
    let html = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("gagal membaca {}: {e}", path.display()));
    Html::parse_document(&html)
}

fn sel(query: &'static str) -> Selector {
    Selector::parse(query).expect("selector tidak valid")
}

fn texts(doc: &Html, query: &'static str) -> Vec<String> {
    doc.select(&sel(query))
        .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
        .collect()
}

fn attr(el: &ElementRef<'_>, name: &str) -> Option<String> {
    el.value().attr(name).map(str::to_string)
}

fn hrefs_of(doc: &Html) -> BTreeSet<String> {
    doc.select(&sel("a[href]"))
        .filter_map(|el| attr(&el, "href"))
        .collect()
}

fn text_of(el: &ElementRef<'_>) -> String {
    el.text().collect::<Vec<_>>().join(" ").trim().to_string()
}

#[test]
fn semua_halaman_terbangun() {
    let (_tmp, out) = build_site();

    for rel in [
        "index.html",
        "inovasi-2026/index.html",
        "inovasi/index.html",
        "inovasi/simdasi-kcda/index.html",
        "inovasi/datvisualizer/index.html",
        "inovasi/pss-bengkulu-tengah/index.html",
        "bukti-dukung-prestasi/2025-pemberian-penghargaan-petugas-layanan-pst-berprestasi.pdf",
        "404.html",
        "css/style.css",
        "js/main.js",
        "favicon.svg",
        "robots.txt",
    ] {
        assert!(out.join(rel).is_file(), "berkas hilang: {rel}");
    }
}

const PDF_BUKTI: &str =
    "/bukti-dukung-prestasi/2025-pemberian-penghargaan-petugas-layanan-pst-berprestasi.pdf";

#[test]
fn beranda_menampilkan_prestasi_personal_dan_inovasi_2026() {
    let (_tmp, out) = build_site();
    let doc = read_page(&out, "index.html");

    let html = doc.select(&sel("html")).next().expect("elemen html");
    assert_eq!(attr(&html, "lang").as_deref(), Some("id"));
    assert_eq!(doc.select(&sel("h1")).count(), 1, "beranda harus satu h1");
    let h1 = texts(&doc, "h1").join(" ");
    assert!(h1.contains("M. Yais"), "h1 tidak memuat nama M. Yais: {h1}");

    let body = text_of(&doc.select(&sel("body")).next().expect("body"));
    assert!(body.contains("Petugas Pelayanan Terbaik PST"));
    assert!(body.contains("Semester II"));
    assert!(body.contains("2025"));
    assert!(body.contains("Membuat 3 inovasi pada tahun 2026"));

    // Dua kartu prestasi: PDF dan tiga inovasi 2026.
    assert_eq!(doc.select(&sel(".prestasi-card")).count(), 2);
    assert_eq!(doc.select(&sel(".brief-list li")).count(), 3);

    let hrefs = hrefs_of(&doc);
    assert!(
        hrefs.contains("/inovasi-2026/"),
        "tidak menaut beranda inovasi"
    );
    assert!(
        hrefs.contains("/inovasi/"),
        "tidak menaut ringkasan inovasi"
    );
    assert!(hrefs.contains("/"), "tidak ada tautan beranda");

    // Tombol utama kartu "3 inovasi" harus menuju beranda lama.
    let cards: Vec<_> = doc.select(&sel(".prestasi-card-inovasi")).collect();
    assert_eq!(cards.len(), 1);
    assert!(cards[0]
        .select(&sel("a[href]"))
        .any(|el| attr(&el, "href").as_deref() == Some("/inovasi-2026/")));

    // Branding personal.
    let brand: Vec<String> = texts(&doc, ".site-header .brand-text strong");
    assert!(
        brand.iter().any(|t| t == "M. Yais"),
        "brand header bukan M. Yais"
    );
    assert!(texts(&doc, ".footer-bottom")
        .iter()
        .any(|t| t.contains("Prestasi & Inovasi M. Yais")));
}

#[test]
fn pdf_bukti_dukung_dipratinjau_dan_dapat_diunduh() {
    let (_tmp, out) = build_site();
    let doc = read_page(&out, "index.html");

    let iframe = doc
        .select(&sel(".prestasi-card-pdf iframe"))
        .next()
        .expect("iframe pratinjau PDF hilang");
    let iframe_src = attr(&iframe, "src").expect("src iframe kosong");
    assert!(
        iframe_src.starts_with(PDF_BUKTI),
        "iframe harus memuat PDF bukti dukung, dapat: {iframe_src}"
    );
    assert!(iframe_src.contains("view=Fit"));
    assert!(attr(&iframe, "title").is_some_and(|t| !t.is_empty()));
    assert!(
        out.join(PDF_BUKTI.trim_start_matches('/')).is_file(),
        "berkas PDF bukti dukung tidak ada di output"
    );

    let download = doc
        .select(&sel(".prestasi-card-pdf a[download]"))
        .next()
        .expect("tombol unduh PDF hilang");
    assert_eq!(attr(&download, "href").as_deref(), Some(PDF_BUKTI));
    assert!(attr(&download, "download").is_some_and(|v| v.ends_with(".pdf")));

    let fallback = doc
        .select(&sel(".prestasi-card-pdf a[target=\"_blank\"]"))
        .next()
        .expect("tautan buka PDF di tab baru hilang");
    assert_eq!(attr(&fallback, "href").as_deref(), Some(PDF_BUKTI));
}

#[test]
fn beranda_inovasi_2026_menampilkan_tiga_kartu_inovasi() {
    let (_tmp, out) = build_site();
    let doc = read_page(&out, "inovasi-2026/index.html");

    assert_eq!(doc.select(&sel(".inovasi-card")).count(), 3);
    assert_eq!(doc.select(&sel(".hero-deck .deck-card")).count(), 3);

    let hrefs = hrefs_of(&doc);
    for (slug, app_url) in SLUGS {
        let detail = format!("/inovasi/{slug}/");
        assert!(
            hrefs.contains(&detail),
            "beranda inovasi tidak menaut {detail}"
        );
        assert!(
            hrefs.contains(app_url),
            "beranda inovasi tidak menaut aplikasi {app_url}"
        );
    }
    assert!(hrefs.contains("/inovasi/"));

    let card_sel = sel(".inovasi-card");
    for (card, (slug, _)) in doc.select(&card_sel).zip(SLUGS) {
        let detail = format!("/inovasi/{slug}/");
        let has_link = card
            .select(&sel("a[href]"))
            .any(|el| attr(&el, "href").as_deref() == Some(detail.as_str()));
        assert!(has_link, "kartu {slug} tidak dapat diklik ke detail");
    }

    let body = text_of(&doc.select(&sel("body")).next().expect("body"));
    assert!(
        body.contains("M. Yais"),
        "beranda inovasi tidak menyebut M. Yais"
    );
    assert!(
        body.contains("2026"),
        "beranda inovasi tidak menegaskan tahun 2026"
    );
}

#[test]
fn halaman_ringkasan_menautkan_detail_dan_aplikasi() {
    let (_tmp, out) = build_site();
    let doc = read_page(&out, "inovasi/index.html");

    let banner_sel = sel(".inovasi-banner");
    let banners: Vec<_> = doc.select(&banner_sel).collect();
    assert_eq!(banners.len(), 3);

    for (banner, (slug, app_url)) in banners.iter().zip(SLUGS) {
        let detail = format!("/inovasi/{slug}/");
        let links: Vec<String> = banner
            .select(&sel("a[href]"))
            .filter_map(|el| attr(&el, "href"))
            .collect();
        assert!(
            links.iter().any(|h| h == &detail),
            "banner {slug} tanpa tautan detail"
        );
        assert!(
            links.iter().any(|h| h == app_url),
            "banner {slug} tanpa tautan aplikasi"
        );
    }

    let breadcrumb: Vec<String> = texts(&doc, ".breadcrumb li");
    assert_eq!(breadcrumb.len(), 2);
    let hrefs = hrefs_of(&doc);
    assert!(hrefs.contains("/"), "tidak ada tautan ke beranda");
    assert!(
        hrefs.contains("/inovasi-2026/"),
        "tidak ada tautan ke beranda inovasi 2026"
    );
}

#[test]
fn halaman_detail_lengkap_dan_terhubung() {
    let (_tmp, out) = build_site();

    for (index, (slug, app_url)) in SLUGS.into_iter().enumerate() {
        let doc = read_page(&out, &format!("inovasi/{slug}/index.html"));

        // Judul utama.
        assert_eq!(doc.select(&sel("h1")).count(), 1, "{slug}: harus satu h1");
        assert!(!texts(&doc, "h1")[0].is_empty(), "{slug}: h1 kosong");

        // Breadcrumb: Beranda / Inovasi / judul.
        let crumbs = texts(&doc, ".breadcrumb li");
        assert_eq!(crumbs.len(), 3, "{slug}: breadcrumb harus 3 tingkat");
        assert_eq!(texts(&doc, ".breadcrumb li a"), vec!["Beranda", "Inovasi"]);

        // Tautan aplikasi + tombol kembali.
        let hrefs = hrefs_of(&doc);
        assert!(
            hrefs.contains(app_url),
            "{slug}: tautan aplikasi {app_url} hilang"
        );
        assert!(
            hrefs.contains("/inovasi/"),
            "{slug}: tautan /inovasi/ hilang"
        );
        assert!(hrefs.contains("/"), "{slug}: tautan beranda hilang");

        // Prev/next.
        let pager: Vec<_> = doc.select(&sel(".pager .pager-card")).collect();
        assert_eq!(pager.len(), 2, "{slug}: pager harus punya dua kartu");
        if index == SLUGS.len() - 1 {
            let next_sel = sel(".pager .pager-next");
            let next = doc.select(&next_sel).next().expect("pager next");
            assert_eq!(
                attr(&next, "href").as_deref(),
                Some("/inovasi-2026/"),
                "{slug}: ujung pager harus ke beranda inovasi"
            );
        }

        // Fitur, alur, narasi.
        assert!(
            doc.select(&sel(".feature-card")).count() >= 3,
            "{slug}: fitur kurang"
        );
        assert!(
            doc.select(&sel(".flow-step")).count() >= 3,
            "{slug}: alur kurang"
        );
        assert!(
            doc.select(&sel(".story-block")).count() >= 3,
            "{slug}: narasi kurang"
        );

        // Galeri: setiap gambar punya alt, caption, dan berkas nyata.
        let shot_sel = sel(".gallery-grid .shot");
        let shots: Vec<_> = doc.select(&shot_sel).collect();
        assert!(!shots.is_empty(), "{slug}: galeri kosong");
        for shot in &shots {
            let link = shot
                .select(&sel("a[data-lightbox]"))
                .next()
                .expect("tautan lightbox hilang");
            let src = attr(&link, "href").expect("href lightbox kosong");
            assert!(
                attr(&link, "data-caption").is_some_and(|c| !c.is_empty()),
                "{slug}: data-caption kosong"
            );
            let img = shot.select(&sel("img")).next().expect("img galeri hilang");
            assert!(
                attr(&img, "alt").is_some_and(|a| !a.is_empty()),
                "{slug}: alt kosong"
            );
            let caption = shot
                .select(&sel("figcaption"))
                .next()
                .map(|el| text_of(&el))
                .unwrap_or_default();
            assert!(!caption.is_empty(), "{slug}: caption kosong");
            let file = out.join(src.trim_start_matches('/'));
            assert!(file.is_file(), "{slug}: berkas galeri hilang: {src}");
        }
    }
}

#[test]
fn semua_tautan_dan_aset_internal_valid() {
    let (_tmp, out) = build_site();

    let pages = [
        "index.html",
        "inovasi-2026/index.html",
        "inovasi/index.html",
        "inovasi/simdasi-kcda/index.html",
        "inovasi/datvisualizer/index.html",
        "inovasi/pss-bengkulu-tengah/index.html",
        "404.html",
    ];

    for page in pages {
        let doc = read_page(&out, page);

        for el in doc.select(&sel("a[href]")) {
            if let Some(href) = attr(&el, "href") {
                check_internal(&out, page, &href);
            }
        }
        for el in doc.select(&sel("img[src]")) {
            if let Some(src) = attr(&el, "src") {
                check_internal(&out, page, &src);
            }
        }
        for el in doc.select(&sel("iframe[src]")) {
            if let Some(src) = attr(&el, "src") {
                check_internal(&out, page, &src);
            }
        }

        // Tidak boleh ada sisa tag template.
        let raw = fs::read_to_string(out.join(page)).unwrap();
        assert!(!raw.contains("{{"), "{page}: sisa `{{{{` di HTML");
        assert!(!raw.contains("{%"), "{page}: sisa `{{%` di HTML");
    }

    let css = fs::read_to_string(out.join("css/style.css")).unwrap();
    assert!(css.contains("data-accent"), "css kehilangan varian aksen");
    assert!(
        css.contains("prefers-reduced-motion"),
        "css kehilangan reduced-motion"
    );

    let js = fs::read_to_string(out.join("js/main.js")).unwrap();
    assert!(js.contains("data-lightbox"), "js kehilangan lightbox");
}

fn check_internal(out: &Path, page: &str, reference: &str) {
    if reference.starts_with('#') {
        return;
    }
    if !reference.starts_with('/') || reference.starts_with("//") {
        return;
    }
    let clean = reference.split('#').next().unwrap_or(reference);
    let clean = clean.split('?').next().unwrap_or(clean);
    let rel = clean.trim_start_matches('/');
    let target = if rel.is_empty() || clean.ends_with('/') || out.join(rel).is_dir() {
        out.join(rel).join("index.html")
    } else {
        out.join(rel)
    };
    assert!(
        target.is_file(),
        "{page}: tautan internal `{reference}` tidak ditemukan ({})",
        target.display()
    );
}
