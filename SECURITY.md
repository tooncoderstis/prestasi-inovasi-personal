# Kebijakan Keamanan

## Versi yang Didukung

| Versi | Didukung |
|-------|----------|
| 0.2.x | ✅ |
| 0.1.x | ✅ |

## Melaporkan Kerentanan

Jika Anda menemukan masalah keamanan, silakan laporkan melalui:

- Masukkan issue privat di repo GitHub (`tooncoderstis/prestasi-inovasi-personal`), atau
- Kirim email ke pemilik repo.

Jangan menyertakan kredensial atau secret dalam issue publik. Rahasia (token GHCR, kredensial registry, Hub portofolio) tidak boleh dikommit ke repo; simpan di `.env` (di-ignore) dan Bitwarden folder `k3s-aasa`.

## Tanggung Jawab Pengguna

Proyek ini tidak memproses data pribadi, tidak ada cookie/analitik/pelacak, dan tidak ada formulir pengguna. Image dibangun di PC lokal dan di-push ke GHCR; target deploy hanya pull image — jangan pernah build di server.