+++
title = "DatVisualizer"
template = "inovasi-page.html"
weight = 2

[extra]
number = "02"
accent = "orange"
kicker = "Dashboard dari Spreadsheet"
tagline = "Dari Google Spreadsheet menjadi dashboard data yang dinamis — tanpa instalasi, tanpa kode."
card_tagline = "Ubah Google Spreadsheet menjadi dashboard dinamis, lengkap dengan ekspor data, API, dan bantuan AI."
summary = "DatVisualizer adalah tool berbasis web yang dapat digunakan siapa saja tanpa harus menginstal untuk memudahkan penyajian data. Utamanya digunakan pada pembinaan statistik sektoral agar OPD dapat membuat visualisasi data dengan sangat mudah — cukup dari Google Spreadsheet, lalu terbit sebagai dashboard yang selalu mengikuti perubahan data."
app_url = "https://datvisualizer.aasa.web.id/"
app_label = "datvisualizer.aasa.web.id"
app_cta = "Buka DatVisualizer"
primary_image = "screenshoot/datvisualizer-4-tampilan-publik.png"
primary_alt = "Tampilan publik dashboard Dinas Pertanian Triwulan 3 dengan kartu statistik luas areal, tanaman menghasilkan, belum menghasilkan, dan rumah tangga perkebunan."

highlights = [
  "Tanpa instalasi: berjalan di browser dan bersumber dari Google Spreadsheet.",
  "Dashboard dinamis dengan ekspor CSV, Excel, JSON, serta akses API.",
  "AI menyiapkan kerangka project; pengguna menyempurnakan lewat page editor.",
]

meta = [
  { label = "Jenis", value = "Tool visualisasi data web" },
  { label = "Pengguna", value = "OPD & pembina statistik sektoral" },
  { label = "Akses", value = "Publik (dashboard diterbitkan)" },
]

problem = "OPD memiliki data di spreadsheet, tetapi mengubahnya menjadi dashboard yang layak tampil biasanya butuh keahlian teknis dan waktu. Data yang sering berubah membuat tampilan cepat kedaluwarsa, sementara kebutuhan berbagi data dalam berbagai format dan sistem sering terlewat."
solution = "Tool web tanpa instalasi yang membaca Google Spreadsheet sebagai sumber data, mengubahnya menjadi dashboard dinamis, dan menyediakan unduhan multi-format, akses API, integrasi AI untuk membuat project, page editor manual, serta publikasi live."
benefit = "OPD dapat membuat visualisasi data sendiri dengan mudah dan data selalu mutakhir. Ketersediaan data dalam berbagai format terjaga, interoperabilitas didukung lewat API, dan proses pembuatan dashboard menjadi jauh lebih cepat."

features = [
  { title = "Tanpa Instalasi", description = "Cukup buka browser. Tidak ada perangkat lunak yang perlu dipasang di komputer OPD." },
  { title = "Sumber Google Spreadsheet", description = "OPD tetap bekerja pada alat yang sudah familiar. Perubahan pada spreadsheet langsung tercermin pada dashboard." },
  { title = "Dashboard Dinamis", description = "Kartu statistik, grafik batang, donat, garis, histogram, dan tabel data yang dapat difilter oleh pembaca." },
  { title = "Unduh Multi-Format", description = "Data tersedia dalam format CSV, Excel, dan JSON untuk mendukung ketersediaan data di berbagai kebutuhan." },
  { title = "Akses API", description = "Mendukung interoperabilitas: perubahan pada sumber data langsung berpengaruh pada media lain yang memanfaatkan sumber yang sama. Akses dan kunci API dapat diatur." },
  { title = "Integrasi AI", description = "Berikan instruksi penyajian data kepada AI agent yang Anda miliki, dan project baru terbuat otomatis mengikuti template — tanpa dibuat manual." },
  { title = "Page Editor Manual", description = "Hasil scaffolding AI tetap dapat diedit: tambah teks, grafik, kartu statistik, tabel, dan atur tema warna tanpa harus bergantung pada AI." },
  { title = "Publikasi Live", description = "Dashboard yang sudah selesai dapat langsung dipublikasikan untuk diakses publik secara live kapan pun dibutuhkan." },
]

workflow = [
  { title = "Siapkan data di Google Spreadsheet", description = "Susun data pada spreadsheet seperti biasa." },
  { title = "Hubungkan sebagai sumber data", description = "DatVisualizer membaca sheet sebagai sumber data dashboard." },
  { title = "Buat project: template atau AI agent", description = "Mulai dari template siap pakai, kanvas baru, atau instruksi ke AI agent." },
  { title = "Sempurnakan di page editor", description = "Atur kartu, grafik, teks, filter, dan tema secara manual." },
  { title = "Publikasikan & bagikan", description = "Terbitkan secara live; bagikan lewat tautan, embed, unduhan, atau API." },
]

screenshots = [
  { src = "screenshoot/datvisualizer-1-beranda.png", alt = "Beranda DatVisualizer dengan header oranye, daftar template contoh seperti Statistik PPDB PAUD/TK, Presentasi Umum, dan Publikasi.", caption = "Beranda DatVisualizer: kelola project, mulai dari template siap pakai, atau buat kanvas baru." },
  { src = "screenshoot/datvisualizer-2-editor-page.png", alt = "Editor halaman DatVisualizer untuk proyek Dinas Pertanian Triwulan dengan kartu statistik, grafik donat, grafik batang, dan panel sumber data.", caption = "Page editor: susun kartu statistik, grafik, dan teks secara bebas; atur sumber data dan filter di panel kanan." },
  { src = "screenshoot/datvisualizer-3-API-Access.png", alt = "Dialog Bagikan dashboard tab API di DatVisualizer dengan pilihan akses agregat terbuka, origin yang diizinkan, dan pembuatan kunci API.", caption = "Pengaturan akses API: atur cakupan akses, origin yang diizinkan, dan kunci API." },
  { src = "screenshoot/datvisualizer-4-tampilan-publik.png", alt = "Tampilan publik dashboard Dinas Pertanian Triwulan 3 dengan kartu statistik luas areal, tanaman menghasilkan, belum menghasilkan, dan rumah tangga perkebunan.", caption = "Tampilan publik: dashboard siap diakses siapa pun, lengkap dengan filter komoditas dan kecamatan." },
]

sections = [
  { heading = "Mengapa DatVisualizer hadir", paragraphs = [
    "Pembinaan statistik sektoral tidak berhenti pada tersedianya data. Data perlu disajikan agar mudah dibaca, dipahami, dan digunakan oleh pengambil keputusan. Namun, tidak setiap OPD memiliki tenaga atau waktu untuk membangun dashboard dari nol.",
    "DatVisualizer menjawab kebutuhan itu sebagai tool berbasis web yang bisa dipakai siapa saja tanpa instalasi. Sumber datanya adalah Google Spreadsheet, sehingga OPD dapat terus mengolah data pada alat yang sudah dikuasai. Hasilnya adalah dashboard data yang bersifat dinamis: ketika data pada spreadsheet berubah, perubahan itu dapat dilihat pada dashboard dari waktu ke waktu.",
  ] },
  { heading = "Data yang hidup dan saling terhubung", paragraphs = [
    "Setiap dashboard tidak hanya menampilkan grafik. Pengguna dapat mengunduh data dalam format CSV, Excel, dan JSON untuk mendukung aspek ketersediaan data dalam berbagai format. Tersedia pula akses API untuk mendukung aspek interoperabilitas, sehingga perubahan pada sumber data dapat langsung berpengaruh pada media lain yang juga memanfaatkan sumber data yang sama.",
    "Dengan pengaturan akses API — cakupan akses, origin yang diizinkan, dan kunci API — pemanfaatan data lintas sistem tetap dapat dikendalikan sesuai kebutuhan.",
  ] },
  { heading = "AI menyiapkan kerangka, manusia menyempurnakan", paragraphs = [
    "Fitur unggulan DatVisualizer adalah integrasi AI. Pengguna dapat memberikan instruksi penyajian data melalui AI agent yang dimilikinya, lalu project baru terbuat secara otomatis mengikuti template yang tersedia — tanpa perlu dibuat manual dari awal.",
    "Hasilnya tetap dapat diedit secara manual di page editor untuk penyempurnaan. AI mengambil peran scaffolding di awal, sedangkan sentuhan akhir — pilihan grafik, penataan kartu, warna, dan penekanan pesan — tetap berada di tangan pengguna tanpa harus bergantung pada AI untuk proses editing.",
  ] },
  { heading = "Untuk pembinaan statistik sektoral", paragraphs = [
    "Dalam pembinaan statistik sektoral, DatVisualizer menjadi jembatan antara data OPD dan publik. OPD dapat membuat visualisasi data dengan sangat mudah, mempublikasikannya secara live, dan membagikannya sebagai tautan, embed, atau API. Dampaknya, penyajian data statistik sektoral menjadi lebih cepat, konsisten, dan terbuka.",
  ] },
]
+++
