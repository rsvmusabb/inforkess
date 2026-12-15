# Kebijakan Keamanan

Terima kasih sudah membantu menjaga InforkesRust tetap aman. Aplikasi ini
memproses data kesehatan yang diunggah pengguna dalam bentuk CSV dan Excel,
jadi laporan keamanan yang bertanggung jawab sangat kami hargai.

## Versi yang Didukung

| Versi | Didukung |
| --- | --- |
| 0.5.x (terbaru) | Ya |
| < 0.5 | Tidak |

## Melaporkan Celah Keamanan

Jangan membuka issue publik untuk celah keamanan, karena detailnya bisa
disalahgunakan sebelum perbaikan tersedia.

Laporkan secara privat lewat fitur pelaporan kerentanan GitHub: buka tab
**Security** pada repo ini, lalu pilih **Report a vulnerability**. Jika
tombol itu belum tersedia, hubungi maintainer lewat profil GitHub-nya dan
minta kanal privat, tanpa mengirim detail eksploitasi di tempat publik.

Sertakan dalam laporan:

- Langkah reproduksi yang bisa diulang.
- Endpoint atau fitur yang terdampak, misalnya parsing unggahan CSV/Excel
  atau endpoint API tertentu.
- Dampak yang mungkin terjadi dan versi aplikasi yang diuji.

Jangan sertakan data kesehatan asli dalam laporan. Gunakan data dummy dari
folder `data/` atau data buatan sendiri.

## Ruang Lingkup

- Parsing dan validasi unggahan CSV dan Excel (.xlsx).
- Endpoint API pada server Axum (`src/main.rs`).
- Logika pengolahan data (`src/logic.rs` dan `src/dummy.rs`).

Di luar ruang lingkup: serangan yang membutuhkan akses fisik ke server,
serta laporan dari pemindai otomatis tanpa bukti dampak nyata.

## Catatan Data

Berkas yang diunggah dibaca ke memori oleh handler server untuk diperiksa
dan dibersihkan, dan tidak ditulis ke disk oleh aplikasi. Data contoh resmi
di folder `data/` adalah data agregat dan data dummy untuk keperluan
kuliah.

## Waktu Tanggap

Kami berusaha menanggapi laporan dalam 7 hari. Perbaikan dirilis setelah
diverifikasi, dan pelapor akan diberi tahu sebelum pengumuman publik
dilakukan.
