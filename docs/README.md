# Dokumentasi

Indeks dokumen proyek Prestasi & Inovasi M. Yais.

| Dokumen | Isi |
|---|---|
| [`../PRD.md`](../PRD.md) | Kebutuhan produk: apa & kenapa (baca per bagian, tidak perlu penuh) |
| [`../STATUS.md`](../STATUS.md) | Kondisi & progres terkini — sumber kebenaran status |
| [`../CHANGELOG.md`](../CHANGELOG.md) | Riwayat rilis (Keep a Changelog + SemVer) |
| [`adr/README.md`](adr/README.md) | Daftar keputusan arsitektur (ADR) |
| [`runbooks/deploy.md`](runbooks/deploy.md) | Prosedur build lokal, push GHCR, deploy EasyPanel via MCP |
| [`handoff.md`](handoff.md) | Serah terima: tahap selesai, sisa pekerjaan opsional, kondisi terakhir |

## Struktur singkat

- `content/` — konten Zola (beranda prestasi `/`, beranda inovasi `/inovasi-2026/`, ringkasan `/inovasi/`, 3 halaman inovasi).
- `templates/` — template Tera (`base.html`, `beranda.html`, `inovasi-home.html`, `inovasi-list.html`, `inovasi-page.html`, `404.html`).
- `static/` — CSS, JS, favicon, screenshot (`static/screenshoot/`), bukti dukung PDF (`static/bukti-dukung-prestasi/`).
- `src/` — server Rust Axum (`lib.rs` + `main.rs`).
- `tests/` — test integrasi situs (`site.rs`, butuh Zola) dan server (`server.rs`).
- `deploy/` — `build-push.ps1` (build image di PC lokal + push GHCR).
- `scripts/hub-report.mjs` — pelaporan progres ke hub portofolio.
