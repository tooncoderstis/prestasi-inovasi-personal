# ADR-0002: Migrasi ke Kubernetes k3s + ArgoCD (gantikan EasyPanel)

- **Status**: Diterima
- **Tanggal**: 2026-12-20
- **Judul**: Migrasi dari EasyPanel ke k3s + ArgoCD

## Konteks

Proyek portofolio **M. Yais** (BPS Kabupaten Bengkulu Tengah) saat ini terdeploy di EasyPanel dengan image Docker `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0`. Domain kanonik `m-prestasi-inovasi-personal.hgteop.easypanel.host` dan domain lama `m-inovasi-bps.hgteop.easypanel.host` (301) sudah aktif. Namun, target deploy di masa depan harus mengikuti best practice Aasa: **Kubernetes (k3s) + ArgoCD**, bukan EasyPanel.

Batasan teknis:
- Build image hanya di PC lokal (tidak di server/EasyPanel).
- Image disimpan di GHCR (private) dan ditarik oleh target deploy k8s.
- Kredensial registry dan kredensial sensitif tidak boleh di-commit ke Git.
- Domain `*.aasa.web.id` adalah domain kanonik untuk aplikasi Aasa.
- Terdapat 3 inovasi digital dengan URL sudah di-revisi ke `kcda.aasa.web.id`, `datvisualizer.aasa.web.id`, `pss-crash-course.aasa.web.id`.

## Keputusan

Migrasikan arsitektur deploy dari EasyPanel ke **Kubernetes k3s + ArgoCD**. Struktur manifest konvensi:
- `apps/<app>/<app>-dev.yaml` (Deployment + Service + Ingress)
- `nodeSelector: env: dev` + toleration `env Equal dev NoSchedule` (untuk node `aasadevid`)
- Ingress Traefik dengan TLS dari Cloudflare Origin CA
- Argo CD Application `aasa-k3s-apps` dari repo `git@github.com:tooncoderstis/aasa-k3s-manifests.git`

## Alasan

1. **Institutional best practice**: Semua proyek Aasa baru target k3s + ArgoCD, bukan EasyPanel.
2. **GitOps**: ArgoCD menyediakan sinkronisasi otomatis dari repo manifest ke klaster.
3. **Kontrol penuh**: Image di-push ke GHCR dari PC lokal, tidak ada dependency build di server.
4. **Klaster sudah ada**: K3s cluster di `F:\aasa\kubernates-server` dengan node `aasasg` (control-plane), `aasaid` (prod), `aasadevid` (dev).
5. **Kredensial aman**: Secret dibuat manual via `kubectl`, tidak ada di Git.

## Konsekuensi

### Positif

- ArgoCD menyinkronisasi otomatis dari `aasa-k3s-manifests.git` ke klaster k3s.
- Image hanya dibuild di PC lokal, push ke GHCR, lalu ditarik k3s — tidak ada build di server.
- Manifest `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml` bisa direview & diff via Git.
- NodeSelector + Toleration memastikan pod dev hanya jalan di node `aasadevid` (IP `149.41.205.34`).
- TLS dari Cloudflare Origin CA (`*.aasa.web.id`) bisa diaktifkan secara native.
- Terpisah dari EasyPanel, mengurangi ketergantungan satu vendor.

### Negatif

- Setup awal klaster k3s & ArgoCD memerlukan waktu (kira-kira 2–3 jam).
- Migrasi domain dari EasyPanel ke klaster k3s memerlukan Cloudflare DNS upsert.
- Domain lama `m-inovasi-bps.hgteop.easypanel.host` → 301 harus dipindahkan ke klaster (boleh lewat Ingress atau Cloudflare Page Rule).
- Lihat ADR-0003/0004 untuk penyesuaian konstanta `CANONICAL_HOST` di `src/lib.rs`.

## Alternatif yang dipertimbangkan

| Opsi | Alasan Diterima/Ditolak |
|------|------------------------|
| **A (rekomendasi)**: k3s + ArgoCD + Traefik | Sesuai best practice Aasa, sudah ada klaster, GitOps. |
| B: EasyPanel | Sudah ada tapi ditolak user — target adalah migrasi ke k8s. |
| C: k3s + Ingress NGINX | Alternatif, tapi klaster Aasa pake Traefik. |
| D: Cloudflare Tunnel / VM tunggal | Tidak pakai k8s, melewati syarat user. |

## Implikasi implementasi

1. **Domain**: `prestasi-inovasi-personal.aasa.web.id` (via Cloudflare DNS ke IP ingress `aasadevid` `149.41.205.34`).
2. **Manifest**: `apps/prestasi-inovasi-personal/prestasi-inovasi-personal-dev.yaml` dibuat di repo ini.
3. **Argo CD Application**: `aasa-k3s-apps` dari repo `aasa-k3s-manifests.git`, path `apps`, recurse.
4. **Ingress TLS**: `prestasi-inovasi-personal.aasa.web.id` dengan secret `wildcard-aasa-origin-tls` dari Cloudflare Origin CA.
5. **Tailscale/break-glass**: Set up Tailscale di node k3s setelah DNS siap.
6. **Kredensial**: Cloudflare token, GHCR token, Argo CD admin di Bitwarden folder `k3s-aasa`, tidak di Git.

## Catatan selanjutnya

- Lihat `docs/runbooks/deploy.md` untuk alur build-push ke GHCR dan deploy k3s.
- Lihat `AGENTS.md` untuk konfigurasi OpenCode skills.paths.
- Jalankan `npm run hub:report` setelah ADR disetujui (status fase menjadi `dikerjakan`).
