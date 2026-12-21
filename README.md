<p align="center">
  <img src="assets/logo.png" alt="Logo InforkesRust" width="180">
</p>

# 🏥 InforkesRust: Aplikasi Pengolahan Data Kesehatan (Minggu 13 dan 14)

<p align="center">
  <a href="https://github.com/rsvmusabb/inforkess/actions/workflows/ci.yml"><img src="https://github.com/rsvmusabb/inforkess/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange" alt="Rust 2024">
  <img src="https://img.shields.io/badge/version-0.5.0-0F766E" alt="Versi 0.5.0">
  <img src="https://img.shields.io/github/last-commit/rsvmusabb/inforkess" alt="Last commit">
  <img src="https://img.shields.io/github/repo-size/rsvmusabb/inforkess" alt="Repo size">
  <img src="https://img.shields.io/github/license/rsvmusabb/inforkess" alt="Lisensi MIT">
</p>

<p align="center"><i>Unggah CSV atau Excel · Periksa kualitas data · Bersihkan satu klik · Dashboard M14 interaktif · Laporan analisis · Visualisasi 3D</i></p>

<p align="center"><img src="https://skillicons.dev/icons?i=rust,threejs,html,css,github,md" alt="Tech"></p>

Aplikasi pengolahan data kesehatan Kelompok 1, mata kuliah Informatika
Kesehatan (AK045238, Bu Emellika Rahmayana, kelas 2IA13 Gunadarma).
Dibangun ulang dari aplikasi Streamlit Python Kelompok 1 ke Rust (Axum +
Tokio) sebagai satu binary, tanpa runtime Python di server. Versi 0.5.0.

Anggota Kelompok 1: Musa Abdul Jabbar, Muhammad Lintar, Rio Derry, Nabil,
Faiz, Zakia.

Tema data (3 jenis SDM dari portal SATUSEHAT Data): Tenaga Ahli Teknologi
Laboratorium Medik, Tenaga Psikologi Klinis, Tenaga Keterapian Fisik.

Kolom dataset: Provinsi, Jenis Fasilitas Kesehatan, Jenis SDM, Jumlah.

## 🖼️ Tampilan

![Dashboard InforkesRust](docs/screenshots/dashboard.png)

![Visualisasi 3D InforkesRust](docs/screenshots/visualisasi-3d.png)

Dua tangkapan layar di atas diambil dari aplikasi yang sudah jalan (data
dummy, 348 baris): Dashboard dengan ringkasan dan Visualisasi 3D dengan
batang per provinsi.

## ✨ Fitur

1. Unggah dataset CSV atau Excel (.xlsx, sheet pertama), atau muat data
   contoh (data asli bersih / data dummy).
2. Tampilkan data yang dimasukkan sebagai tabel, lengkap dengan kolom
   Status (Valid / Bermasalah) dan paginasi 50 baris per halaman.
3. Pemeriksaan kualitas data: nilai kosong, baris duplikat, format tidak
   konsisten (nama provinsi), tipe data tidak sesuai (Jumlah berisi teks),
   nilai tidak valid (Jumlah negatif). Hasilnya tampil sebagai ringkasan
   validasi (total baris, baris valid, baris bermasalah, persentase valid)
   dan galat per jenis.
4. Pemetaan Kolom (CSV): file CSV yang nama headernya bukan keempat kolom
   standar tidak langsung ditolak. Panel Pemetaan Kolom muncul, tiap kolom
   sumber dipetakan ke satu kolom standar (atau Abaikan), dengan tebakan
   awal dari nama dan alias umum (Wilayah -> Provinsi, Faskes -> Jenis
   Fasilitas Kesehatan, Jml -> Jumlah). Setiap kolom standar dipakai
   paling banyak satu kali; keempatnya wajib terpetakan sebelum diperiksa.
   File Excel belum dipetakan (headernya dibaca server).
5. Pembersihan satu klik: hapus duplikat, seragamkan format teks
   (singkatan DI / DKI / NTT dipertahankan), ubah teks jadi angka (gagal
   jadi kosong), negatif jadi kosong, lalu tangani nilai kosong dengan
   tiga strategi: hapus baris, isi 0, atau isi median / modus.
   Menampilkan sebelum dan sesudah, log perubahan, dan data hasil bersih.
6. Unduh dataset hasil pembersihan (CSV).
7. Tab Buat Data Dummy: buat data dummy dari data asli dengan 5 jenis
   kesalahan sengaja (missing, duplikat, format, tipe, nilai tidak valid),
   lengkap dengan dokumentasi kesalahannya.
8. Alur interaktif 4 langkah di atas layar utama (Unggah Data, Periksa
   Kualitas, Bersihkan, Dashboard M14 & Unduh): tiap langkah adalah tombol
   nyata yang menjalankan aksinya, menampilkan status nyata dari data
   (mis. "31 kesalahan", "325 baris bersih"), dan langkah yang
   prasyaratnya belum ada tetap nonaktif.
9. Dashboard M14: kartu ringkasan (total SDM tercatat, provinsi tercakup,
   jenis SDM, jenis fasilitas, skor kebersihan data), grafik perbandingan
   per jenis SDM, per jenis fasilitas, dan distribusi antarprovinsi, 5
   provinsi tertinggi dan 5 terendah, tabel data, plus filter interaktif
   (provinsi, jenis SDM, fasilitas) yang menghitung ulang semua kartu,
   grafik, peringkat, dan tabel. Sumber datanya adalah data bersih yang
   sedang aktif; kalau belum dibersihkan, dashboard memakai data contoh
   yang sudah dibersihkan server.
10. Laporan Analisis: penjelasan hasil analisis deskriptif yang dihitung
    langsung dari data bersih aktif (total dan rerata per provinsi,
    perbandingan ketiga SDM dengan pangsa persen, provinsi tertinggi dan
    terendah, distribusi per fasilitas, kesimpulan). Tombol "Cetak /
    Simpan sebagai PDF" memakai cetak browser.
11. Dashboard: 4 KPI (total baris, total kesalahan, baris bersih, total
    SDM tercatat), donat skor kualitas, galat per jenis, agregat per
    provinsi, dan status pipeline.
12. Modelling: alur ETL 5 tahap yang bisa diklik dan disimulasikan, ERD
    dari dataset aktif, dan toggle aturan validasi yang menghitung ulang
    total dan skor saat diubah.
13. Visualisasi 3D: batang RoundedBox dengan bevel di panggung studio
    (diadaptasi dari file kiriman Mas, data live dari data bersih aktif,
    bukan hardcode), dinding skala, label angka terproyeksi, tooltip
    raycast, peringkat klik sorot dengan tween kamera, susunan
    klaster/baris, dan kartu ringkasan.

Catatan jujur: Dashboard M14 di atas adalah dashboard interaktif di
dalam aplikasi ini, bukan file Power BI (.pbix). File .pbix tidak bisa
dibuat dari VM ini (butuh Power BI Desktop di Windows). Data contoh
juga berstruktur tiruan SATUSEHAT, bukan data asli dari portal; data
asli tetap harus diunduh dari portal SATUSEHAT Data lalu diunggah
lewat aplikasi.

## Logika: sama dengan aplikasi Python

Fungsi `periksa_data`, `bersihkan_data`, dan `rapikan_teks` di `src/logic.rs`
mereplikasi 1:1 logika `app.py` di aplikasi Streamlit Kelompok 1, termasuk
aturan normalisasi provinsi dan urutan langkah pembersihan. Hanya satu
penyimpangan yang diketahui dan didokumentasikan di `src/logic.rs`:
duplikat dihitung dari kesamaan keempat kolom sebagai teks mentah (di
Python, `duplicated()` menganggap NaN sama dengan NaN). Pada data dummy,
keenam baris duplikat adalah salinan baris bersih tanpa nilai kosong,
jadi hasilnya sama: 6.

Hasil yang terverifikasi (tes otomatis dan curl):

- Data dummy (348 baris): 31 kesalahan: missing 8, duplikat 6, format 8,
  tipe 5, invalid 4.
- Setelah dibersihkan (strategi hapus baris): 325 baris, semua pemeriksaan 0.
- Data asli (342 baris): 0 kesalahan.

## Cara jalan lokal

```sh
cargo run
# buka http://127.0.0.1:8502
```

Port bisa diubah dengan variabel lingkungan `PORT`:

```sh
PORT=8080 cargo run
```

Tambah `?contoh=dummy` atau `?contoh=asli` di alamat untuk langsung
memuat data contoh saat halaman dibuka.

## Tes

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

## Cara jalan di VPS 1

Binary release dibangun di VM lalu disalin ke VPS 1 dan dijalankan sebagai
systemd service `inforkesrust` (port 8502):

```sh
cargo build --release
# salin target/release/inforkesrust ke VPS 1 (jalur Tailscale, user agentuser):
#   /home/agentuser/inforkesrust/inforkesrust
```

Isi service (`/etc/systemd/system/inforkesrust.service` di VPS 1, perlu
sudo di VPS):

```ini
[Unit]
Description=Aplikasi Pengolahan Data Kesehatan Inforkes Kelompok 1 (Rust)
After=network.target

[Service]
User=agentuser
WorkingDirectory=/home/agentuser/inforkesrust
ExecStart=/home/agentuser/inforkesrust/inforkesrust
Environment=PORT=8502
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

Lalu:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now inforkesrust
sudo systemctl status inforkesrust
curl http://<IP-Tailscale-VPS-1>:8502/health
```

Aplikasi dibuka dari perangkat yang sudah masuk Tailscale:
`http://<IP-Tailscale-VPS-1>:8502/`

Catatan: salin binary hanya setelah service dihentikan dulu. Menimpa binary
yang sedang jalan gagal karena filenya terkunci.

## Akses publik (tanpa Tailscale, untuk demo di kelas)

Aplikasi ini juga dibuka ke internet publik lewat Cloudflare Quick
Tunnel (cloudflared, sudah terpasang di VPS 1). Tidak ada port firewall
yang dibuka; VPS 1 berada di balik NAT sehingga akses langsung ke port
8502 dari internet publik tidak bisa.

Tunnel dijalankan sebagai user systemd service
`inforkesrust-tunnel` di VPS 1 (user agentuser, `Restart=always`,
otomatis jalan lagi saat reboot), isinya:

```ini
[Service]
ExecStart=/home/agentuser/.local/bin/cloudflared tunnel --url http://127.0.0.1:8502
StandardOutput=append:/home/agentuser/inforkesrust-tunnel.log
StandardError=append:/home/agentuser/inforkesrust-tunnel.log
```

URL publiknya acak (`https://<nama-acak>.trycloudflare.com`) dan
**berubah setiap kali service tunnel direstart**. Jangan jadikan URL
itu sebagai alamat permanen di dokumen atau slide. Ambil URL yang
sedang aktif dari log tunnel di VPS 1:

```sh
# di VPS 1 (user agentuser):
grep -o 'https://[a-z0-9-]*\.trycloudflare\.com' ~/inforkesrust-tunnel.log | sort -u
systemctl --user status inforkesrust-tunnel --no-pager
```

Cek service dan ambil ulang URL sebelum demo di kelas. Kalau service
tunnel mati, nyalakan lagi dengan
`systemctl --user enable --now inforkesrust-tunnel`, lalu ambil URL
barunya dari log seperti di atas.

Akses Tailscale tetap jalan berdampingan dengan tunnel publik ini
(port dan service aplikasi tidak berubah).

Untuk URL publik yang tetap (tidak berubah saat restart), perlu Named
Tunnel Cloudflare + domain sendiri: itu butuh akun Cloudflare dan
domain, dan belum disiapkan di sini.

## Endpoint API

- `GET /`: halaman aplikasi
- `GET /static/three.min.js`: pustaka Three.js (cache immutable)
- `GET /health`: `{"status": "ok", "versi": "0.5.0"}`
- `GET /api/contoh/asli` dan `GET /api/contoh/dummy`: unduh CSV contoh
- `POST /api/periksa-csv`: body CSV mentah, balasan JSON laporan + baris
- `POST /api/periksa`: multipart field `file` (CSV atau XLSX)
- `POST /api/bersihkan-csv?strategi=hapus|nol|median`: body CSV mentah
- `POST /api/bersihkan`: multipart field `file` (CSV atau XLSX) + field `strategi`
- `GET /api/bersihkan-contoh?contoh=dummy&strategi=hapus`: unduh CSV bersih
- `GET /api/bersihkan-contoh-json?contoh=dummy&strategi=hapus`: JSON hasil
  bersih data contoh (dipakai Dashboard M14 dan Laporan Analisis)
- `POST /api/dummy`: JSON `{missing, duplikat, format, tipe, invalid, seed}`,
  balasan JSON baris dummy + dokumentasi + CSV + laporan

Batas unggahan: file CSV/XLSX pada endpoint multipart dan body CSV
mentah dibatasi 5 MiB per unggahan (data contoh hanya sekitar 21 KiB).
Unggahan yang melewati batas ditolak dengan HTTP 413, dan pembacaan
file berhenti saat batas terlampaui, bukan sesudah seluruh file
tertampung di memori.

## Struktur proyek

```text
inforkess/
├── src/
│   ├── main.rs      # server Axum: route, gzip, cache, handler multipart
│   ├── lib.rs       # pintu masuk library: ekspor modul dummy dan logic
│   ├── dummy.rs     # pembuat data dummy dengan 5 jenis kesalahan sengaja
│   └── logic.rs     # periksa_data, bersihkan_data, rapikan_teks, baca XLSX
├── static/
│   ├── index.html   # antarmuka: Dashboard, Modelling, Visualisasi 3D
│   └── three.min.js # Three.js (r186) untuk Visualisasi 3D
├── data/            # CSV contoh (asli 342 baris, dummy 348 baris) + dokumentasi
├── tests/           # tes unit + fixture contoh.xlsx
├── docs/
│   └── screenshots/ # tangkapan layar asli dari aplikasi yang sudah jalan
├── .github/
│   └── workflows/   # CI: fmt, clippy, test, build release
├── Cargo.toml
├── DESIGN.md        # token dan pola antarmuka
├── SECURITY.md      # kebijakan dan pelaporan keamanan
└── CHANGELOG.md     # riwayat versi
```

## Cara kontribusi

Lihat [CONTRIBUTING.md](CONTRIBUTING.md). Intinya: fork, buat branch,
pastikan `cargo fmt`, `cargo clippy`, dan `cargo test` hijau sebelum
buka PR.

## Keamanan

Menemukan celah keamanan? Jangan buka issue publik. Ikuti jalur pelaporan
privat di [SECURITY.md](SECURITY.md), dan jangan sertakan data kesehatan
asli dalam laporan; pakai data dummy dari folder `data/`.

## Desain

Lihat `DESIGN.md`: satu aksen teal `#0F766E`, banner navy `#1F3864`,
satu radius `10px`, tanpa gradien/glow/kaca, ikon SVG sebaris, nol emoji
sebagai ikon.

## Data contoh

`data/data_asli_kelompok1.csv` (342 baris bersih) dan
`data/data_dummy_kelompok1.csv` (348 baris, 31 kesalahan sengaja) adalah
data contoh Kelompok 1 (struktur tiruan SATUSEHAT). `data/dokumentasi_dummy.txt`
mendokumentasikan tiap kesalahan yang disuntikkan ke data dummy.

## Lisensi

MIT: lihat [LICENSE](LICENSE). Copyright (c) 2026 Musa Abdul Jabbar.

## Kontributor

Repo ini dikerjakan 4 orang. Daftar lengkapnya di
[graphs/contributors](https://github.com/rsvmusabb/inforkess/graphs/contributors).
