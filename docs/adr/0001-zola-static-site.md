# ADR-0001: Situs statis dengan Zola (SSG Rust)

- **Status**: Diterima
- **Tanggal**: 2026-12-18
- **Judul**: Situs statis dengan Zola (SSG Rust)

## Konteks

Proyek adalah portofolio web statis 5 halaman (beranda, ringkasan `/inovasi/`, dan 3 halaman detail inovasi) dengan galeri screenshot. Pemilik proyek memilih **Rust** sebagai stack. Proyek harus ringan, mudah diuji, tidak butuh basis data, dan dibangun di PC lokal.

## Keputusan

Situs dihasilkan dengan **Zola 0.23.6** (static site generator berbasis Rust, template Tera, konten Markdown + front matter TOML) dan output `public/` bersifat 100% statis. Gaya ditulis dengan CSS custom (tanpa Node/Tailwind), interaksi lightbox dengan JavaScript vanilla.

## Alasan

- Output statis: cepat, aman, SEO ramah, mudah di-host.
- Data tiap inovasi tersimpan terstruktur di front matter; beranda dan `/inovasi/` membaca section yang sama (tanpa duplikasi).
- `zola build` & `zola check` satu binary Rust; cocok dengan preferensi stack Rust.
- Tanpa dependensi npm runtime; `package.json` hanya untuk skrip `hub:report`.
- Zola mendukung build lokal di Windows (`.tools/zola/zola.exe`) dan di Docker.

## Konsekuensi

### Positif

- build cepat, jejak kecil, template mudah dirawat, gambar & konten terpusat.
- data tiap inovasi tersimpan terstruktur di front matter; beranda dan `/inovasi/` membaca section yang sama (tanpa duplikasi).
- `zola build` & `zola check` satu binary Rust; cocok dengan preferensi stack Rust.
- Tanpa dependensi npm runtime; `package.json` hanya untuk skrip `hub:report`.

### Negatif

- logika template memakai Tera (bukan Rust).
- jaminan kualitas mengandalkan integration test Rust yang memeriksa HTML hasil build.

## Alternatif yang dipertimbangkan

- **Astro + Tailwind** — semula direkomendasikan, tetapi pemilik proyek memilih Rust.
- **Axum + Askama me-render langsung** — semua Rust, tetapi runtime lebih berat dan tidak menghasilkan situs statis.
- **Leptos/Yew (WASM SPA)** — bundle besar, SEO & waktu muat lebih buruk untuk 5 halaman.
- **SSG Rust custom** — biaya perawatan tinggi, reinvent fitur Zola.