# Cara Kontribusi

Terima kasih sudah mau bantu repo ini. Aturannya singkat saja.

## Mulai

1. Fork repo ini, lalu clone fork kamu.
2. Buat branch dari `master` dengan nama yang jelas, misalnya
   `fix/validasi-tipe` atau `feat/ekspor-excel`.
3. Jalankan aplikasi secara lokal:

```sh
cargo run
# buka http://127.0.0.1:8502
```

## Sebelum buka PR

Pastikan ketiganya hijau di komputermu:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Kalau ada yang merah, perbaiki dulu di branch yang sama. Jangan matikan
linter atau skip test supaya CI hijau.

## Buka PR

- Satu PR untuk satu perubahan. Jangan campur perbaikan bug dengan
  fitur baru dalam satu PR.
- Judulnya pendek dan jelas, tanpa emoji.
- Deskripsinya singkat: apa yang berubah dan kenapa. Sebut file yang
  berubah kalau tidak jelas dari diff.
- Kalau PR menyentuh tampilan, lampirkan tangkapan layar dari aplikasi
  yang sudah jalan.

## Lapor bug

Buka issue pakai template Bug Report. Tulis langkah yang bisa diulang,
apa yang terjadi, dan apa yang seharusnya terjadi. Kalau bisa, sertakan
cuplikan log atau tangkapan layar.

## Aturan main

- Jangan ubah file workflow GitHub (`.github/workflows`).
- Jangan karang data. Pakai data contoh yang sudah ada di repo.
- Ikuti `DESIGN.md`: navy dan teal saja.
- Jangan hapus fitur yang sudah ada.
