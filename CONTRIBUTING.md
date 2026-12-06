# Berkontribusi ke Inforkess

Terima kasih sudah mau berkontribusi. Alurnya singkat saja:

## Cara Berkontribusi

1. **Fork** repo `rsvmusabb/inforkess`, lalu **clone** fork kamu.
2. Buat **branch baru dari `master`**, namanya jelas, contoh `feat/dashboard` atau `fix/validasi`.
3. Jalankan lokal pakai `cargo run`, bukanya di port 8502.
4. Sebelum buka PR, pastikan di komputermu sudah hijau semua:
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
5. Buka PR: **satu PR, satu perubahan saja**. Judulnya pendek tanpa emoji. Deskripsinya tulis apa yang berubah dan kenapa. Kalau ubah tampilan, lampirkan screenshot.
6. CI jalan setelah PR dibuka. Kalau kamu kontributor baru, CI-nya butuh persetujuan dulu.
7. Maintainer akan review. Kalau ada yang salah, akan diminta perbaikan. Kalau sudah benar dan disetujui, PR di-merge pakai merge commit.

## Yang Perlu Diingat

- Merge bukan berarti langsung live di VPS. Deploy tetap menunggu perintah maintainer.
- Jangan ubah file workflow GitHub (`.github/workflows`).
- Jangan karang data. Pakai data contoh yang sudah ada di repo.
- Ikuti `DESIGN.md`: navy dan teal saja, tanpa gradien, glow, atau glass.
- Jangan hapus fitur yang sudah ada.
