# ADR-0004: Personal branding M. Yais, beranda prestasi, pratinjau PDF, dan rename layanan

- **Status**: Diterima
- **Tanggal**: 2026-12-18

## Konteks
Proyek awalnya adalah etalase tiga inovasi BPS Bengkulu Tengah (`/` = beranda inovasi, `/inovasi/` = ringkasan, 3 halaman detail). Pemilik proyek meminta revisi:
1. Project di-rename menjadi `prestasi-inovasi-personal`, termasuk layanan EasyPanel.
2. Beranda `/` diganti menjadi portofolio prestasi personal **M. Yais** berisi dua prestasi: Petugas Pelayanan Terbaik PST BPS Kabupaten Bengkulu Tengah Semester II 2025 (dengan lampiran PDF yang dipratinjau langsung + tombol unduh) dan pembuatan tiga inovasi pada 2026 (dengan informasi ringkas seperti hero beranda inovasi lama, tombol menuju beranda inovasi).
3. Beranda inovasi lama dipindah ke `/inovasi-2026/`; seluruh project difokuskan ke personal branding M. Yais, tetapi halaman inovasi tetap fokus pada fungsi dan manfaat serta menegaskan karya tahun 2026.
4. Desain dan tata letak yang sudah ada tidak diubah.

Kendala teknis:
- Server mengirim `X-Frame-Options: DENY` dan `frame-ancestors 'none'` untuk semua respons, sehingga PDF tidak bisa dipratinjau inline di iframe.
- Rename service lewat EasyPanel MCP mensyaratkan service berhenti lebih dulu.
- Domain baru harus tetap menjaga tautan lama yang sudah tersebar.

## Keputusan
- **Struktur halaman**: `/` = beranda prestasi personal (`template = "beranda.html"`), `/inovasi-2026/` = beranda inovasi lama (`content/inovasi-2026/index.md`, `template = "inovasi-home.html"`), `/inovasi/` dan tiga detail tetap.
- **PDF bukti dukung**: berkas dipindah ke `static/bukti-dukung-prestasi/2025-pemberian-penghargaan-petugas-layanan-pst-berprestasi.pdf`; halaman memuat iframe pratinjau (`#view=Fit&navpanes=0&toolbar=0`), tombol unduh (`download`), dan tautan cadangan tab baru.
- **Header PDF**: khusus `.pdf`, server mengirim `Content-Type: application/pdf`, `Content-Disposition: inline`, `X-Frame-Options: SAMEORIGIN`, CSP `frame-ancestors 'self'`. Halaman HTML tetap `DENY` + `frame-ancestors 'none'`. Tidak ada pelonggaran CSP untuk skrip.
- **Rename project**: paket Cargo/npm, binary, `SERVICE_NAME`, `/healthz`, Dockerfile, CI, dan dokumentasi menjadi `prestasi-inovasi-personal` versi 0.2.0; repo GitHub di-rename (`tooncoderstis/prestasi-inovasi-personal`).
- **EasyPanel**: service `m`/`inovasi-bps` dihentikan sementara lalu di-rename menjadi `m`/`prestasi-inovasi-personal` (bukan membuat service baru). Image diganti ke `ghcr.io/tooncoderstis/prestasi-inovasi-personal:0.2.0` dengan kredensial registry yang sama (tidak ditulis ke file). Domain baru `m-prestasi-inovasi-personal.hgteop.easypanel.host` dibuat dan dijadikan primary; domain lama tetap terpasang dan diarahkan ke service yang sama.
- **Redirect domain lama**: server mengembalikan `301 Moved Permanently` dari `m-inovasi-bps.hgteop.easypanel.host` ke `m-prestasi-inovasi-personal.hgteop.easypanel.host` dengan path + query yang sama.
- **Hub**: slug/nama project menjadi `prestasi-inovasi-personal` / "Prestasi & Inovasi M. Yais".

## Alasan
- Memindahkan beranda lama ke `/inovasi-2026/` menjaga konten, tautan ringkasan `/inovasi/`, dan detail tetap utuh tanpa mengubah desain.
- Pratinjau inline membutuhkan pelonggaran framing hanya pada berkas PDF, bukan pada halaman HTML, sehingga permukaan keamanan tetap minimal.
- Rename service (bukan buat baru) mempertahankan domain, kredensial registry, dan konfigurasi yang sudah ada.
- Redirect 301 mencegah tautan lama yang sudah tersebar mati.

## Konsekuensi
- **Positif**: portofolio personal tampil di `/`; PDF bukti dukung dapat dilihat langsung dan diunduh; tautan lama tetap hidup.
- **Positif**: build image tetap di PC lokal (`deploy/build-push.ps1`), server hanya pull.
- **Negatif**: perubahan slug hub membuat entri proyek baru di hub; riwayat slug lama tetap tersimpan terpisah.
- **Netral**: GHCR tetap private; paket baru memakai kredensial pull yang sama di service EasyPanel.
