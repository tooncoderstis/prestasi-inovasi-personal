# STATUS — Prestasi & Inovasi M. Yais

> **Sumber kebenaran status & progres.** Baca file ini dulu sebelum melanjutkan pekerjaan.
> Riwayat rilis: [`CHANGELOG.md`](CHANGELOG.md) · Keputusan: [`docs/adr/`](docs/adr/) · Kebutuhan: [`PRD.md`](PRD.md).
> **Jangan simpan kredensial di file ini.**

- **Terakhir diperbarui**: 2026-12-20
- **Status sesi**: **berjalan** — scaffold dokumentasi (PRD/STATUS/CHANGELOG/ADR/AGENTS) sudah ditulis; deploy k3s + ArgoCD masih menunggu manifest & kredensial Bitwarden.
- **Versi terbaru**: 0.2.0 (live di EasyPanel; migrasi k3s belum aktif)
- **Versi produksi aktif**: 0.2.0 (EasyPanel)
- **Platform**: Zola 0.23.6 (situs statis) + Rust Axum (server) · Docker image GHCR · EasyPanel (saat ini) → k3s + ArgoCD (target)

## TL;DR (konteks 30 detik)
Portofolio personal **M. Yais** (BPS Kabupaten Bengkulu Tengah) dengan beranda prestasi dan inovasi. Beranda `/` memuat dua prestasi: Petugas Pelayanan Terbaik PST BPS Kabupaten Bengkulu Tengah Semester II 2025 (dengan pratinjau PDF + unduh) dan pembuatan tiga inovasi digital pada 2026. Beranda inovasi lama pindah ke `/inovasi-2026/`; ringkasan `/inovasi/` dan tiga halaman detail tetap. Link aplikasi inovasi sudah di-revisi ke domain `*.aasa.web.id` (kcda, datvisualizer, pss-crash-course). Repo sudah di-rename `prestasi-inovasi-personal`; rilis 0.2.0 live di EasyPanel dengan image `:0.2.1` lokal. Target migrasi deploy ke **k3s + ArgoCD** (ADR-0005) sedang disusun.

## Checklist Tahap
| Tahap | Judul | Status |
|---|---|---|
| 1.1 | Fondasi & scaffold | ✅ |
| 1.2 | Server Rust Axum + pipeline build | ✅ |
| 1.3 | Desain: beranda, ringkasan 3 inovasi, 3 detail | ✅ |
| 1.4 | Deploy (GHCR + EasyPanel) & hub portofolio | ✅ |
| 2.1 | Beranda personal prestasi & inovasi + pindah beranda lama ke `/inovasi-2026/` | ✅ |
| 2.2 | Pratinjau PDF, tombol unduh, dan header server | ✅ |
| 2.3 | Rename project, build image lokal, deploy EasyPanel & redirect domain | ✅ |
| 2.4 | Verifikasi live, dokumentasi, dan lapor hub | ✅ |
| 3.1 | Revisi link inovasi lama → domain aasa.web.id | ✅ |
| 3.2 | Build image lokal & deploy ke Kubernetes (k3s + ArgoCD, bukan EasyPanel) | ⬜ |
| 3.3 | Bootstrap scaffold dokumentasi & agen (PRD/STATUS/CHANGELOG/ADR/AGENTS) | ✅ |
| 3.4 | Hub portofolio & CI | ✅ |
| 3.5 | Verifikasi live di k3s + ArgoCD & lapor hub | ⬜ |

> Fase dikerjakan: tandai 🔄 saat mulai dan ✅ saat selesai, lalu jalankan `npm run hub:report` di tiap perubahan — hub portofolio mengirim notifikasi (inbox + Web Push).

## Kondisi saat ini
- **Kode 0.2.0 siap**: 6 halaman (`/`, `/inovasi-2026/`, `/inovasi/`, 3 detail), PDF bukti dukung dipratinjau inline + tombol unduh, branding M. Yais, penanda inovasi 2026.
- **Kualitas gate lokal hijau**: `zola build`, `zola check`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --locked` (17 test: 10 server + 7 situs).
- **UI terverifikasi Playwright lokal & live**: pratinjau PDF tampil, tombol kartu 3 inovasi menuju `/inovasi-2026/`, tanpa overflow horizontal di 375/768/1024/1440, lightbox/dropdown tetap berfungsi.
- **Live 0.2.0** (EasyPanel) di `https://m-prestasi-inovasi-personal.hgteop.easypanel.host`: `/healthz` 200 (`version: 0.2.0`), 6 halaman 200, rute tak dikenal 404, PDF `application/pdf` inline (`SAMEORIGIN`, CSP `frame-ancestors 'self'`).
- **Link inovasi baru** (via front matter): `kcda.aasa.web.id`, `datvisualizer.aasa.web.id`, `pss-crash-course.aasa.web.id` — sudah diperbarui di content & `tests/site.rs`.
- **Image**: `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.1` dan `:latest` (linux/amd64), dibangun lokal via `deploy/build-push.ps1`.
- **Kubernetes k3s + ArgoCD (target)**: ADR-0005 ditulis. Manifest `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml` (Deployment + Service + Ingress) siap; belum di-apply ke klaster. NodeSelector `env: dev` (node `aasadevid` IP `149.41.205.34`), image `:0.2.1`, Argo CD application `aasa-k3s-apps`.
- **EasyPanel**: masih aktif sebagai environment saat ini (0.2.0). Migrasi ke k3s menunggu ArgoCD aplikasi & DNS `*.aasa.web.id` selesai.
- **Repo GitHub**: `tooncoderstis/prestasi-inovasi-personal`.
- **PC lokal tanpa MSVC build tools**: build memakai `rust-lld` + Windows SDK hasil `xwin splat` (`.tools/xwin-sdk`) lewat `. .tools/env.ps1` (lokal, tidak di-commit).
- **Docker Desktop**: aktif di PC lokal; build image `:0.2.1` sukses dan di-push ke GHCR.
- **Kredensial**: tidak disimpan di repo/file ini; ambil dari Bitwarden folder `k3s-aasa` (Cloudflare token, GHCR token, Argo CD admin, DB secrets) saat deploy k3s.

- **Sesi 2026-12-20**: scaffold dokumentasi ditulis (ADR-0005, ADR-README update, PRD/STATUS/CHANGELOG/AGENTS update). Build image `:0.2.1` sudah di-push ke GHCR. Deployment ke k3s + ArgoCD belum dijalankan (menunggu manifest `apps/…-dev.yaml`, kredensial `ghcr-pull`, dan ArgoCD application `aasa-k3s-apps`).

## Yang belum selesai / menunggu

| Item | Status | Catatan |
|---|---|---|
| Commit & push perubahan 0.2.0 ke GitHub | ⬜ | Working tree masih berisi perubahan belum di-commit |
| Deploy manifest k3s `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml` | ⬜ | Butuh kredensial `ghcr-pull` (Bitwarden k3s-aasa) & ArgoCD app `aasa-k3s-apps` |
| Buat secret k3s (`ghcr-pull`, `wildcard-aasa-origin-tls`) via `kubectl` manual | ⬜ | Jangan commit ke Git |
| Upsert DNS Cloudflare → IP ingress `aasadevid` (149.41.205.34) untuk `*.aasa.web.id` | ⬜ | `scripts/cf-dns-upsert.ps1` (token dari Bitwarden) |
| Jadikan paket GHCR public / pastikan `ghcr-pull` valid | ⬜ | Paket 0.2.0/0.2.1 masih private |
| Rotasi/pembersihan paket lama `portofolio-inovasi-bps` | ⬜ | Untuk rollback 0.1.0 |
| Tinjau PR Dependabot | ⬜ | Beberapa PR gagal karena bump mayor |

## Cara menjalankan & menguji
```powershell
. .\.tools\env.ps1
.\.tools\zola\zola.exe build          # hasil di public/
.\.tools\zola\zola.exe check --skip-external-links
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo run                             # server lokal di http://127.0.0.1:8080
.\deploy\build-push.ps1 -Tag 0.2.1 -Push -AlsoLatest   # build image lokal & push GHCR
kubectl apply -f k8s/ --dry-run=client   # validasi manifest k8s (jika kubeconfig aktif)
npm run hub:report                       # lapor progres ke hub portofolio
```

## Rilis
`.\deploy\build-push.ps1 -Tag 0.2.1 -Push -AlsoLatest` (di PC lokal) → push GHCR → deploy via Argo CD (repo `aasa-k3s-manifests.git`, path `apps`, application `aasa-k3s-apps`). Detail: [`docs/runbooks/deploy.md`](docs/runbooks/deploy.md) dan ADR-0005.

## Referensi cepat
- PRD: `PRD.md` · Changelog: `CHANGELOG.md` · ADR: `docs/adr/README.md` (termasuk ADR-0005 migrasi ke k3s) · Runbook: `docs/runbooks/deploy.md` · Handoff: `docs/handoff.md`