# DESIGN.md — InforkesRust (M13)

Arah: aplikasi pengolahan data kesehatan Kelompok 1 harus terasa tenang,
rapi, dan bisa dipakai saat demo di kelas. Data yang diprioritaskan, bukan
hiasan.

## Token
- Aksen: teal `#0F766E` (tombol utama, tab aktif, angka yang sudah bersih).
- Navy: `#1F3864` (banner judul saja).
- Latar: putih `#FFFFFF`; panel abu `#F1F5F9`; garis `#E2E8F0`.
- Teks: `#0F172A`; teks sekunder `#475569`; sub banner `#CBD5E1`.
- Satu radius: `10px` di semua kartu, tombol, input, dan banner.
- Satu keluarga font: tumpukan font sistem (`system-ui, -apple-system,
  "Segoe UI", sans-serif`). Tidak memakai Inter atau font unduhan lain.
- Satu set ikon: SVG sebaris, satu gaya garis tipis. Nol emoji sebagai ikon.

## Aturan
- Tanpa gradien, tanpa glow, tanpa efek kaca.
- Tanpa kartu di dalam kartu; metrik memakai kartu putih berbingkai.
- Satu bagian per layar; hierarki jelas; jarak antar bagian 16–24px.
- Semua state dirancang: kosong (belum ada data), memuat, galat, sukses.
- Target sentuh minimal 44px; fokus keyboard terlihat (outline navy).
- Tabel dibungkus kontainer scroll horizontal; tidak ada overflow halaman.
- Bahasa antarmuka: Indonesia.

## Pola (v0.3.0, pola utama: referensi "Validasi data" Clicks&Ads)
- Alur 3 langkah di atas tab: 1 Muat Data, 2 Periksa Data, 3 Bersihkan dan
  Unduh. Langkah aktif teal, langkah selesai centang teal. Tab Buat Data
  Dummy adalah alat terpisah, bukan langkah keempat.
- Ringkasan validasi di tab Periksa: Total Baris, Baris Valid, Baris
  Bermasalah, Persentase Valid, plus batang valid (teal) lawan bermasalah
  (merah muda).
- Galat per jenis: 5 baris (Nilai Kosong, Duplikat, Format, Tipe, Tidak
  Valid) dengan jumlah dan batang merah, lebar sebanding dengan yang
  terbesar.
- Ringkasan per Jenis SDM: total Jumlah dan jumlah baris per jenis SDM,
  batang teal.
- Tabel: kolom Status (lencana Valid teal / Bermasalah merah), baris
  bermasalah berlatar merah muda. Tabel data dan tabel bersih punya cari
  (filter teks) dan halaman (50 baris per halaman, tombol Sebelumnya /
  Berikutnya). Sub-tabel (duplikat, tipe, tidak valid) tetap tanpa halaman.
- Tombol dinonaktifkan selama proses async berjalan (cegah klik ganda).
- Versi aplikasi tampil di banner (diambil dari /health).
- Upload menerima CSV dan Excel (.xlsx, sheet pertama, header dipetakan
  tanpa memperhatikan huruf besar/kecil).
- Pemetaan kolom (CSV): file CSV yang nama headernya bukan keempat kolom
  standar tidak langsung ditolak — panel Pemetaan Kolom muncul, tiap kolom
  sumber dipetakan ke satu kolom standar (atau Abaikan). Tebakan awal dari
  nama yang sama persis, lalu alias umum (Wilayah -> Provinsi, Faskes ->
  Jenis Fasilitas Kesehatan, Jml -> Jumlah). Setiap kolom standar dipakai
  paling banyak satu kali; keempatnya wajib terpetakan sebelum diperiksa.
- Pemetaan kolom (Excel): header .xlsx dibaca server lewat `POST /api/kolom`
  sebelum diperiksa; kalau ada kolom wajib yang tidak cocok nama, panel
  Pemetaan Kolom yang sama muncul. Pemetaan dikirim sebagai field `pemetaan`
  (objek JSON sumber -> standar) bersama file ke `/api/periksa` dan
  `/api/bersihkan`; server menerapkannya ke teks CSV hasil konversi sebelum
  validasi. Nama sumber dicocokkan tanpa memperhatikan huruf besar/kecil.

## Performa (v0.3.0)
- Server mengirim gzip (tower-http CompressionLayer): halaman utama 31.978
  byte jadi 8.633 byte.
- Cache-Control: halaman utama `no-cache`, data contoh CSV
  `public, max-age=3600`.
- JSON periksa/clean tetap berisi semua baris; tabel hanya me-render
  halaman yang aktif (50 baris).
