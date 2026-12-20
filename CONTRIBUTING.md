# Kontribusi

Salin dari `AGENTS.md` (Project Bootstrap):

1. Baca `STATUS.md`, `PRD.md`, `docs/adr/`, dan ekor `CHANGELOG.md`.
2. Ikuti DoD: `kode → test → formatter → entri CHANGELOG → update STATUS → ADR bila keputusan → npm run hub:report`.
3. Mulai fase: tandai baris fase di `STATUS.md` menjadi 🔄, lalu `npm run hub:report`. Fase selesai: tandai ✅ lalu `npm run hub:report` lagi.
4. Conventional Commits; jangan commit rahasia (`.env` di-ignore).
5. Setiap route/endpoint ber-mutasi harus punya test; situs statis diverifikasi oleh `tests/site.rs`.
6. Deploy ke k3s + ArgoCD (bukan EasyPanel). Manifest di `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml`.
7. Build image hanya di PC lokal (`deploy/build-push.ps1`); jangan build di server.
8. Pelaporkan progres ke hub portofolio: `npm run hub:report`.

## Perintah penting

```powershell
. .\.tools\env.ps1
.\.tools\zola\zola.exe build
.\.tools\zola\zola.exe check --skip-external-links
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run hub:report
```