# Runbook Deploy — Prestasi & Inovasi M. Yais

Prinsip: **build di PC lokal**, push image ke GHCR, EasyPanel hanya **pull** image. Provisioning lewat MCP EasyPanel (programatik, tanpa klik UI). Jangan pernah build di server.

- **Repo**: `tooncoderstis/prestasi-inovasi-personal` (public; URL lama dialihkan GitHub)
- **Image**: `ghcr.io/tooncoderstis/prestasi-inovasi-personal:<tag>` (paket private; EasyPanel menariknya dengan kredensial registry yang tersimpan di service)
- **EasyPanel**: project `m`, service `prestasi-inovasi-personal`
- **Domain kanonik**: `https://m-prestasi-inovasi-personal.hgteop.easypanel.host`
- **Domain lama**: `https://m-inovasi-bps.hgteop.easypanel.host` → terpasang di service yang sama; server mengembalikan 301 ke domain kanonik (path + query dipertahankan)
- **Healthcheck**: `GET /healthz` → `200` `{"status":"ok","service":"prestasi-inovasi-personal","version":"<tag>"}`

## 1. Prasyarat lokal (Windows)

- Rust (`~/.cargo/bin`), Docker Desktop (linux/amd64), `gh` login (`tooncoderstis`), `node` ≥ 20.
- Zola 0.23.6: `.tools/zola/zola.exe` (tidak di-commit; unduh dari rilis resmi `getzola/zola`).
- Linker lokal: `. .\.tools\env.ps1` (rust-lld + Windows SDK hasil `xwin splat`).
- Login GHCR sekali: `gh auth token | docker login ghcr.io -u tooncoderstis --password-stdin`.
- MCP EasyPanel aktif di opencode (`EASYPANEL_API_KEY`).

## 2. Quality gate lokal

```powershell
. .\.tools\env.ps1
.\.tools\zola\zola.exe check --skip-external-links
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## 3. Build & push image (lokal)

```powershell
.\deploy\build-push.ps1 -Tag 0.2.0 -Push -AlsoLatest
```

Skrip membangun `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0` dan `:latest` untuk `linux/amd64`, lalu push. Pastikan Docker Desktop aktif dan login GHCR memakai token yang valid.

Paket GHCR tetap **private**; EasyPanel menarik image memakai kredensial registry yang tersimpan di service.

## 4. Provisioning / update EasyPanel via MCP

Gunakan tool `easypanel` (`search_procedures` dulu untuk skema persis, lalu `execute_query` / `execute_mutation` / `execute_destructive`; `updateAppSourceImage`, `updateAppEnv`, `deployAppService`, `stopAppService`, `renameService`, `setPrimaryDomain` wajib lewat `execute_destructive`).

### Kondisi saat ini (0.2.0)
- Service `m`/`prestasi-inovasi-personal` aktif dengan image `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0`, env `PORT=8080`, `STATIC_DIR=/app/static`, `APP_VERSION=0.2.0`, `TZ=Asia/Jakarta`.
- Dua domain terpasang di service: `m-prestasi-inovasi-personal.hgteop.easypanel.host` (primary) dan `m-inovasi-bps.hgteop.easypanel.host`.

### Rilis berikutnya
1. `inspectAppService { projectName: "m", serviceName: "prestasi-inovasi-personal" }` → ambil `source.username` / `source.password` untuk kredensial registry (jangan ditulis ke file/dokumen).
2. `updateAppSourceImage { projectName: "m", serviceName: "prestasi-inovasi-personal", image: "ghcr.io/tooncoderstis/prestasi-inovasi-personal:<tag>", username, password }`.
3. `updateAppEnv { projectName: "m", serviceName: "prestasi-inovasi-personal", env: "PORT=8080\nSTATIC_DIR=/app/static\nAPP_VERSION=<tag>\nTZ=Asia/Jakarta" }`.
4. `deployAppService { projectName: "m", serviceName: "prestasi-inovasi-personal", forceRebuild: false }`.
5. Bila service dalam keadaan nonaktif: `startAppService`.

### Bila perlu rename / domain baru
- Rename service: `stopAppService` → `renameService` → lanjutkan update source/env → `deployAppService` (service aktif kembali).
- Domain baru: `createDomain` (destination service `m`/`prestasi-inovasi-personal`, port 8080, https true) lalu `setPrimaryDomain { id }`.
- Server akan otomatis 301 dari host lama ke host kanonik (`CANONICAL_HOST` di `src/lib.rs`) — pastikan konstanta itu sesuai domain baru bila domain berubah lagi.

## 5. Verifikasi live

```powershell
# /healthz → 200 version 0.2.0
Invoke-WebRequest -UseBasicParsing https://m-prestasi-inovasi-personal.hgteop.easypanel.host/healthz
# Halaman: /, /inovasi-2026/, /inovasi/, 3 detail → 200; rute tak dikenal → 404
# PDF → 200 application/pdf; X-Frame-Options: SAMEORIGIN; CSP frame-ancestors 'self'; Content-Disposition: inline
# Domain lama → 301 ke domain kanonik dengan path yang sama
curl.exe -s -o NUL -D - "https://m-inovasi-bps.hgteop.easypanel.host/inovasi/?x=1"
```

## 6. Rollback

Ubah image ke tag sebelumnya via `updateAppSourceImage`, lalu `deployAppService`. Untuk 0.1.0, image lama masih ada di `ghcr.io/tooncoderstis/portofolio-inovasi-bps:0.1.0` (paket lama).

## 7. Lapor progres ke hub

```powershell
npm run hub:report
```

Fase di `STATUS.md`: tandai 🔄 saat mulai, ✅ saat selesai, jalankan `npm run hub:report` tiap perubahan.
