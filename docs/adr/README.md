# Architecture Decision Records (ADR)

Setiap keputusan teknis penting dicatat di sini agar dapat ditelusuri. Format mengikuti template [`0000-template.md`](0000-template.md).

| ADR | Judul | Status | Tanggal |
|---|---|---|---|
| [0001](0001-zola-static-site.md) | Situs statis dengan Zola (SSG Rust) | Diterima | 2026-12-18 |
| [0002](0002-server-rust-axum-dan-deploy-easypanel.md) | Server Rust Axum tanpa nginx & deploy EasyPanel via GHCR | Digantikan oleh ADR-0005 | 2026-12-18 |
| [0003](0003-ghcr-private-dan-service-di-project-m.md) | Paket GHCR privat & service EasyPanel di project `m` | Digantikan oleh ADR-0005 | 2026-12-18 |
| [0004](0004-personal-branding-beranda-prestasi-dan-domain-baru.md) | Personal branding M. Yais, beranda prestasi, pratinjau PDF, dan rename layanan | Diterima | 2026-12-18 |
| [0005](0005-migrasi-ke-k3s-argocd.md) | Migrasi dari EasyPanel ke k3s + ArgoCD | Diterima | 2026-12-20 |
