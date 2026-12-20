# Prestasi & Inovasi M. Yais

Portofolio personal **M. Yais** — BPS Kabupaten Bengkulu Tengah. Berisi dua prestasi: **Petugas Pelayanan Terbaik PST BPS Kabupaten Bengkulu Tengah Semester II 2025** (dengan pratinjau PDF + unduh bukti dukung) dan **Membuat 3 inovasi pada tahun 2026**: **Simdasi KCDA**, **DatVisualizer**, dan **PSS Bengkulu Tengah**.

**Live**: https://m-prestasi-inovasi-personal.hgteop.easypanel.host
**Domain lama**: https://m-inovasi-bps.hgteop.easypanel.host → 301 ke domain baru

## Halaman
- `/` — beranda portofolio prestasi & inovasi M. Yais (beranda awal)
- `/inovasi-2026/` — beranda inovasi 2026 (tiga inovasi dalam satu ekosistem)
- `/inovasi/` — ringkasan tiga inovasi (kartu dapat diklik ke detail)
- `/inovasi/simdasi-kcda/` — detail Simdasi KCDA
- `/inovasi/datvisualizer/` — detail DatVisualizer
- `/inovasi/pss-bengkulu-tengah/` — detail PSS Bengkulu Tengah
- `/bukti-dukung-prestasi/2025-pemberian-penghargaan-petugas-layanan-pst-berprestasi.pdf` — bukti dukung PDF (pratinjau inline + unduh)

## Fitur
- Beranda personal dengan dua kartu prestasi: pratinjau PDF inline + tombol unduh, serta ringkasan tiga inovasi 2026 dengan tombol ke `/inovasi-2026/`.
- Halaman detail inovasi dengan narasi, fitur unggulan, alur kerja, galeri screenshot ber-caption, dan lightbox.
- Navigasi konsisten: navbar sticky (Beranda + dropdown Inovasi), breadcrumb, tombol "Buka Aplikasi", prev/next antar-inovasi.
- Responsif, aksesibel, tanpa pelacak; tema warna mengikuti identitas tiap inovasi.

## Stack
- **Situs**: Zola 0.23.6 (SSG Rust) + Tera + CSS custom + JavaScript vanilla.
- **Server**: Rust (Axum + Tokio + tower-http) menyajikan `STATIC_DIR` dengan `/healthz`, header keamanan, redirect domain lama, dan pratinjau PDF same-origin.
- **Deploy**: Docker image (dibangun di PC lokal) → GHCR → EasyPanel, domain `m-prestasi-inovasi-personal.hgteop.easypanel.host`.

## Menjalankan
```powershell
. .\.tools\env.ps1
.\.tools\zola\zola.exe build      # hasil di public/
cargo run                         # http://127.0.0.1:8080
```

## Testing
```powershell
. .\.tools\env.ps1
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
.\.tools\zola\zola.exe check --skip-external-links
cargo test --locked
```

## Dokumentasi
- Kebutuhan: [`PRD.md`](PRD.md)
- Status: [`STATUS.md`](STATUS.md)
- Riwayat rilis: [`CHANGELOG.md`](CHANGELOG.md)
- Keputusan: [`docs/adr/`](docs/adr/)
- Runbook: [`docs/runbooks/deploy.md`](docs/runbooks/deploy.md)

## Kontribusi
Lihat [`CONTRIBUTING.md`](CONTRIBUTING.md).
