# Changelog

Semua perubahan penting didokumentasikan di file ini.

Format mengikuti [Keep a Changelog](https://keepachangelog.com) dan proyek ini menganut [Semantic Versioning](https://semver.org).

Status terkini: [`STATUS.md`](STATUS.md).

## [Unreleased]

### Added
- Link aplikasi inovasi di-revisi ke domain `*.aasa.web.id`: `kcda.aasa.web.id`, `datvisualizer.aasa.web.id`, `pss-crash-course.aasa.web.id`
- Build image `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.1` (linux/amd64) di PC lokal & push ke GHCR (bukan di server)
- Manifest Kubernetes k3s: `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml` (Deployment + Service + Ingress Traefik)
- ADR-0005 migrasi dari EasyPanel ke k3s + ArgoCD; Argo CD application `aasa-k3s-apps`
- Health files: `CODEOWNERS`, `SECURITY.md`, `CONTRIBUTING.md`, `LICENSE`; CI `.github/workflows/ci.yml`

### Changed
- Target deploy diubah dari EasyPanel ke Kubernetes k3s + ArgoCD (ADR-0005)
- Versi image 0.2.1

## [0.2.0] - 2026-12-18
### Added
- Beranda personal `/` untuk **M. Yais** berisi dua prestasi: Petugas Pelayanan Terbaik PST BPS Kabupaten Bengkulu Tengah Semester II 2025 (dengan pratinjau PDF inline + tombol unduh bukti dukung) dan pembuatan tiga inovasi pada 2026 (ringkasan + tombol ke beranda inovasi).
- Halaman `/inovasi-2026/` sebagai lokasi baru beranda inovasi lama; ringkasan `/inovasi/` dan tiga halaman detail tetap.
- Bukti dukung PDF di `static/bukti-dukung-prestasi/` dengan header server `Content-Disposition: inline` dan framing same-origin khusus PDF.
- Redirect 301 dari domain lama `m-inovasi-bps.hgteop.easypanel.host` ke domain baru `m-prestasi-inovasi-personal.hgteop.easypanel.host` (path + query dipertahankan).
- Test situs untuk beranda prestasi, PDF unduhan/pratinjau, beranda inovasi 2026; test server untuk PDF inline dan redirect domain lama.
- ADR 0004 dan pembaruan runbook deploy/handoff/STATUS/PRD.

### Changed
- Project di-rename menjadi `prestasi-inovasi-personal` (Cargo, npm, Docker image, binary, `/healthz`, service EasyPanel, repo GitHub) dan versi menjadi 0.2.0.
- Branding situs, navigasi, footer, dan halaman 404 difokuskan ke Prestasi & Inovasi M. Yais; halaman inovasi menegaskan karya tahun 2026 tanpa mengubah fungsi/manfaat dan tata letak.
- Desain, CSS, dan tata letak halaman inovasi dipertahankan; hanya ditambah style kartu prestasi, profil, dan bingkai PDF.
- Service EasyPanel `m`/`inovasi-bps` di-rename menjadi `m`/`prestasi-inovasi-personal` dengan image `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0`.
- Hub portofolio memakai slug `prestasi-inovasi-personal` dan nama "Prestasi & Inovasi M. Yais".

## [0.1.0] - 2026-12-18
### Added
- Scaffold dokumentasi proyek (PRD, STATUS, ADR, runbook), agen, dan health files.
- Situs statis Zola: beranda, halaman ringkasan `/inovasi/`, dan 3 halaman detail inovasi (Simdasi KCDA, DatVisualizer, PSS Bengkulu Tengah) dengan galeri screenshot & lightbox.
- Server Rust Axum (`/healthz`, header keamanan, gzip, 404 kustom) + Dockerfile multi-stage.
- Test situs (`tests/site.rs`) dan test server (`tests/server.rs`), plus CI GitHub Actions (fmt, clippy, `zola check`, `cargo test`).
- Build & push image lokal `deploy/build-push.ps1` ke GHCR (`0.1.0`, `latest`).
- Deploy EasyPanel: project `m`, service `inovasi-bps`, domain `https://m-inovasi-bps.hgteop.easypanel.host` (ADR 0003).
- Pelaporan progres ke hub portofolio (`npm run hub:report`).
