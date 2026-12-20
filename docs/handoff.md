# Handoff — Prestasi & Inovasi M. Yais

- **Tanggal handoff**: 2026-12-18
- **Versi**: 0.2.0 (live di produksi)
- **Status sesi**: **ditutup** — seluruh tahap pengembangan, deploy, dan verifikasi selesai; tidak ada proses proyek yang berjalan di PC.
- **Sumber kebenaran status**: [`../STATUS.md`](../STATUS.md)

## Ringkasan produk

Portofolio personal **M. Yais** (BPS Kabupaten Bengkulu Tengah):

- **Beranda `/`** — hero personal + dua prestasi:
  1. **Petugas Pelayanan Terbaik PST BPS Kabupaten Bengkulu Tengah Semester II 2025** — pratinjau PDF inline + tombol unduh bukti dukung.
  2. **Membuat 3 inovasi pada tahun 2026** — informasi ringkas seperti hero beranda inovasi + tombol menuju `/inovasi-2026/`.
- **`/inovasi-2026/`** — beranda inovasi lama (tiga kartu & dek inovasi), fokus fungsi & manfaat, menegaskan karya 2026.
- **`/inovasi/`** — ringkasan tiga inovasi.
- **`/inovasi/<slug>/`** — detail Simdasi KCDA, DatVisualizer, PSS Bengkulu Tengah.
- **PDF bukti dukung** — `/bukti-dukung-prestasi/2025-pemberian-penghargaan-petugas-layanan-pst-berprestasi.pdf`.

Stack: Zola 0.23.6 (SSG) + binary Rust Axum yang menyajikan `STATIC_DIR` (tanpa nginx), image Docker dibangun di PC lokal lalu di-push ke GHCR, EasyPanel hanya pull image.

- **Live**: https://m-prestasi-inovasi-personal.hgteop.easypanel.host
- **Domain lama**: https://m-inovasi-bps.hgteop.easypanel.host → 301 ke domain baru
- **Repo**: https://github.com/tooncoderstis/prestasi-inovasi-personal
- **Image**: `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0` dan `:latest` (linux/amd64), paket GHCR private
- **EasyPanel**: project `m`, service `prestasi-inovasi-personal`, domain kanonik `m-prestasi-inovasi-personal.hgteop.easypanel.host` (HTTPS → port 8080)

## Tahap selesai

| Tahap | Judul | Status | Bukti |
|---|---|---|---|
| 1.1 | Fondasi & scaffold | ✅ | Dokumen proyek, ADR, runbook, CI, health files, `.gitignore`, `package.json` |
| 1.2 | Server Rust Axum + pipeline build | ✅ | `src/lib.rs`, `src/main.rs`, `Dockerfile`, `deploy/build-push.ps1`, test server |
| 1.3 | Desain: beranda, ringkasan 3 inovasi, 3 detail | ✅ | Halaman Zola, CSS responsif, lightbox, dropdown; UI terverifikasi Playwright |
| 1.4 | Deploy (GHCR + EasyPanel) & hub portofolio | ✅ | Image `0.1.0`/`latest`, service live, `/healthz` 200, CI hijau, `hub:report` sukses |
| 2.1 | Beranda personal prestasi & inovasi + pindah beranda lama ke `/inovasi-2026/` | ✅ | `templates/beranda.html`, `content/inovasi-2026/index.md`, `templates/inovasi-home.html`; test situs |
| 2.2 | Pratinjau PDF, tombol unduh, dan header server | ✅ | PDF inline (`SAMEORIGIN`, CSP `frame-ancestors 'self'`), tombol `download`; test server + situs |
| 2.3 | Rename project, build image lokal, deploy EasyPanel & redirect domain | ✅ | Repo & service di-rename; image `0.2.0`/`latest`; domain baru + redirect 301 |
| 2.4 | Verifikasi live, dokumentasi, dan lapor hub | ✅ | 6 halaman 200, PDF inline, redirect 301, Playwright live, `hub:report` sukses |

## Sisa pekerjaan / belum selesai (opsional, tidak menghalangi)

| Item | Status | Catatan |
|---|---|---|
| Commit & push perubahan 0.2.0 ke repo `tooncoderstis/prestasi-inovasi-personal` | ⬜ | Seluruh perubahan kode/dokumen masih di working tree (belum di-commit); lanjutkan di sesi berikutnya |
| Jadikan paket GHCR public | ⬜ | Butuh classic PAT dengan scope `write:packages`/`delete:packages`; saat ini EasyPanel memakai kredensial registry di service (ADR 0003/0004). |
| Tinjau PR Dependabot | ⬜ | Beberapa PR gagal: bump mayor `actions/checkout` dan dependensi Cargo tertentu. |
| Rotasi kredensial registry GHCR | ⬜ | Kredensial read:packages tersimpan di setting service EasyPanel `m`/`prestasi-inovasi-personal`; rotasi bila token dicabut/diganti. |
| Rotasi/pembersihan paket lama `portofolio-inovasi-bps` | ⬜ | Paket GHCR lama masih ada untuk rollback 0.1.0. |

## Verifikasi terakhir

- `/healthz` → 200 `{"status":"ok","service":"prestasi-inovasi-personal","version":"0.2.0"}`
- `/`, `/inovasi-2026/`, `/inovasi/`, 3 halaman detail → 200; rute tak dikenal → 404
- PDF → 200 `application/pdf`, `X-Frame-Options: SAMEORIGIN`, `Content-Security-Policy: frame-ancestors 'self'`, `Content-Disposition: inline`
- Domain lama `/` dan `/inovasi/?x=1` → 301 ke domain baru dengan path+query tetap
- Playwright live: pratinjau PDF tampil; tombol 3 inovasi 2026 → `/inovasi-2026/`; tanpa overflow horizontal di 375/768/1024/1440; dropdown & lightbox berfungsi
- Quality gate lokal hijau: `zola build`, `zola check`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --locked` (17 test)
- Hub: `OK prestasi-inovasi-personal: 8 fase terbaca`

## Cara melanjutkan

```powershell
. .\.tools\env.ps1
.\.tools\zola\zola.exe check --skip-external-links
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked

# Rilis image berikutnya (lokal) lalu deploy via MCP EasyPanel
.\deploy\build-push.ps1 -Tag 0.2.1 -Push -AlsoLatest
# lalu updateAppSourceImage + updateAppEnv + deployAppService pada m / prestasi-inovasi-personal
```

Lihat [`runbooks/deploy.md`](runbooks/deploy.md), ADR [`0002`](adr/0002-server-rust-axum-dan-deploy-easypanel.md), [`0003`](adr/0003-ghcr-private-dan-service-di-project-m.md), dan [`0004`](adr/0004-personal-branding-beranda-prestasi-dan-domain-baru.md).

## Kondisi mesin setelah sesi ditutup (2026-12-18)

- **Server lokal**: dihentikan; tidak ada listener di port proyek (8080).
- **Container Docker proyek**: tidak ada yang berjalan; sisa container milik proyek lain dalam keadaan `Exited`.
- **Docker Desktop**: dihentikan (`docker desktop stop`).
- **Browser Playwright**: tab ditutup, Chrome yang dipakai Playwright ditutup.
- **Proses build/test**: tidak ada `cargo`/`rustc`/`zola`/`node` proyek yang berjalan.
- Rahasia ada di `.env` lokal (gitignored), tidak pernah di-commit. Jangan menyalin kredensial ke dokumen.
- Dengan demikian PC aman untuk langsung dimatikan.
