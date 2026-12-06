//! Logika murni M13: pemeriksaan dan pembersihan data.
//!
//! Replikasi 1:1 dari logika Python di `~/workspace/inforkes-app/app.py`
//! (`periksa_data`, `bersihkan_data`, `rapikan_teks`, `kolom_numerik`).
//! Satu-satunya penyimpangan yang disengaja: duplikat dihitung dari
//! kesamaan keempat kolom sebagai teks mentah. Di Python, `duplicated()`
//! menganggap NaN sama dengan NaN; di data dummy, keenam baris duplikat
//! adalah salinan baris bersih (tanpa nilai kosong), jadi hasilnya sama:
//! 6. Tidak ada penyimpangan lain yang diketahui.

use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub const KOLOM: [&str; 4] = [
    "Provinsi",
    "Jenis Fasilitas Kesehatan",
    "Jenis SDM",
    "Jumlah",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baris {
    pub provinsi: String,
    pub fasilitas: String,
    pub sdm: String,
    pub jumlah: String,
}

impl Baris {
    pub fn new(provinsi: &str, fasilitas: &str, sdm: &str, jumlah: &str) -> Self {
        Self {
            provinsi: provinsi.to_string(),
            fasilitas: fasilitas.to_string(),
            sdm: sdm.to_string(),
            jumlah: jumlah.to_string(),
        }
    }

    pub fn nilai(&self, kolom: &str) -> &str {
        match kolom {
            "Provinsi" => &self.provinsi,
            "Jenis Fasilitas Kesehatan" => &self.fasilitas,
            "Jenis SDM" => &self.sdm,
            _ => &self.jumlah,
        }
    }

    pub fn set_nilai(&mut self, kolom: &str, nilai: String) {
        match kolom {
            "Provinsi" => self.provinsi = nilai,
            "Jenis Fasilitas Kesehatan" => self.fasilitas = nilai,
            "Jenis SDM" => self.sdm = nilai,
            _ => self.jumlah = nilai,
        }
    }

    pub fn sebagai_vec(&self) -> Vec<String> {
        vec![
            self.provinsi.clone(),
            self.fasilitas.clone(),
            self.sdm.clone(),
            self.jumlah.clone(),
        ]
    }
}

/// Satu baris CSV mentah dipisah dengan memperhatikan tanda kutip.
fn pecah_baris_csv(baris: &str) -> Vec<String> {
    let mut hasil = Vec::new();
    let mut kini = String::new();
    let mut dalam_kutip = false;
    let mut chars = baris.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if dalam_kutip => {
                if chars.peek() == Some(&'"') {
                    kini.push('"');
                    chars.next();
                } else {
                    dalam_kutip = false;
                }
            }
            '"' => dalam_kutip = true,
            ',' if !dalam_kutip => {
                hasil.push(kini.trim().to_string());
                kini = String::new();
            }
            _ => kini.push(c),
        }
    }
    hasil.push(kini.trim().to_string());
    hasil
}

fn kutip_csv(nilai: &str) -> String {
    if nilai.contains(',') || nilai.contains('"') || nilai.contains('\n') {
        format!("\"{}\"", nilai.replace('"', "\"\""))
    } else {
        nilai.to_string()
    }
}

/// Baca teks CSV. Header dipetakan berdasarkan nama kolom, jadi urutan
/// kolom di file boleh berbeda. Kolom di luar keempat kolom wajib diabaikan.
pub fn baca_csv(teks: &str) -> Result<Vec<Baris>, String> {
    let mut baris_teks: Vec<&str> = teks.lines().collect();
    baris_teks.retain(|b| !b.trim().is_empty());
    if baris_teks.is_empty() {
        return Err("File CSV kosong.".to_string());
    }
    let header = pecah_baris_csv(baris_teks[0]);
    let mut indeks: HashMap<String, usize> = HashMap::new();
    for (i, h) in header.iter().enumerate() {
        indeks.insert(h.trim().to_string(), i);
    }
    for kolom in KOLOM {
        if !indeks.contains_key(kolom) {
            return Err(format!(
                "Kolom wajib tidak ditemukan: {kolom}. Kolom yang ada: {}.",
                header.join(", ")
            ));
        }
    }
    let mut hasil = Vec::new();
    for teks_baris in &baris_teks[1..] {
        let sel = pecah_baris_csv(teks_baris);
        let ambil = |kolom: &str| -> String {
            let i = indeks[kolom];
            sel.get(i).cloned().unwrap_or_default()
        };
        hasil.push(Baris::new(
            &ambil("Provinsi"),
            &ambil("Jenis Fasilitas Kesehatan"),
            &ambil("Jenis SDM"),
            &ambil("Jumlah"),
        ));
    }
    Ok(hasil)
}

pub fn tulis_csv(baris: &[Baris]) -> String {
    let mut keluar = String::new();
    keluar.push_str("Provinsi,Jenis Fasilitas Kesehatan,Jenis SDM,Jumlah\n");
    for b in baris {
        let sel: Vec<String> = b.sebagai_vec().iter().map(|v| kutip_csv(v)).collect();
        keluar.push_str(&sel.join(","));
        keluar.push('\n');
    }
    keluar
}

/// Baca file Excel (.xlsx): ambil sheet pertama, baris pertama = header,
/// petakan kolom berdasarkan nama (tanpa memperhatikan huruf besar/kecil
/// dan spasi), lalu kembalikan teks CSV yang sama seperti `tulis_csv`.
/// Kolom di luar keempat kolom wajib diabaikan, sama seperti `baca_csv`.
pub fn xlsx_ke_csv(data: &[u8]) -> Result<String, String> {
    use calamine::{Data, Reader, Xlsx};
    use std::io::Cursor;
    let mut wb: Xlsx<Cursor<Vec<u8>>> = Xlsx::new(Cursor::new(data.to_vec()))
        .map_err(|e| format!("File Excel tidak bisa dibaca: {e}"))?;
    let nama = wb
        .sheet_names()
        .into_iter()
        .next()
        .ok_or_else(|| "File Excel tidak punya sheet.".to_string())?;
    let range = wb
        .worksheet_range(&nama)
        .map_err(|e| format!("Sheet pertama tidak bisa dibaca: {e}"))?;
    let mut baris_iter = range.rows();
    let header: Vec<String> = match baris_iter.next() {
        Some(r) => r.iter().map(sel_ke_teks).collect(),
        None => return Err("File Excel kosong.".to_string()),
    };
    let mut indeks: HashMap<String, usize> = HashMap::new();
    for (i, h) in header.iter().enumerate() {
        indeks.insert(h.trim().to_lowercase(), i);
    }
    for kolom in KOLOM {
        if !indeks.contains_key(&kolom.to_lowercase()) {
            return Err(format!(
                "Kolom wajib tidak ditemukan: {kolom}. Kolom yang ada: {}.",
                header.join(", ")
            ));
        }
    }
    let mut hasil = Vec::new();
    for r in baris_iter {
        if r.iter().all(|c| matches!(c, Data::Empty)) {
            continue;
        }
        let ambil = |kolom: &str| -> String {
            let i = indeks[&kolom.to_lowercase()];
            r.get(i).map(sel_ke_teks).unwrap_or_default()
        };
        hasil.push(Baris::new(
            &ambil("Provinsi"),
            &ambil("Jenis Fasilitas Kesehatan"),
            &ambil("Jenis SDM"),
            &ambil("Jumlah"),
        ));
    }
    if hasil.is_empty() {
        return Err("File Excel tidak punya baris data.".to_string());
    }
    Ok(tulis_csv(&hasil))
}

fn sel_ke_teks(sel: &calamine::Data) -> String {
    use calamine::Data;
    match sel {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{}", *f as i64)
            } else {
                format!("{f}")
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::Error(e) => format!("{e:?}"),
        Data::DateTime(d) => format!("{d:?}"),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
    }
}

/// Sama seperti `float()` Python: "49.0", "-12", "1.200" lolos; "45 orang"
/// dan "dua puluh lima" gagal. Rust `f64::from_str` punya perilaku yang sama
/// untuk nilai-nilai ini.
pub fn parse_angka(teks: &str) -> Option<f64> {
    let t = teks.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok()
}

fn kolom_numerik(baris: &[Baris], kolom: &str) -> bool {
    let terisi = baris
        .iter()
        .filter(|b| !b.nilai(kolom).trim().is_empty())
        .count();
    if terisi == 0 {
        return false;
    }
    let bisa = baris
        .iter()
        .filter(|b| parse_angka(b.nilai(kolom)).is_some())
        .count();
    bisa as f64 / terisi as f64 >= 0.8
}

fn kunci_format(nilai: &str) -> String {
    nilai
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Debug, Clone, Serialize)]
pub struct GrupFormat {
    pub kolom: String,
    pub kunci: String,
    pub bentuk: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Laporan {
    pub baris: usize,
    pub kolom: Vec<String>,
    pub missing_per_kolom: Vec<(String, usize)>,
    pub missing_total: usize,
    pub duplikat: usize,
    pub duplikat_baris: Vec<usize>,
    pub duplikat_grup_baris: Vec<usize>,
    pub format_grup: Vec<GrupFormat>,
    pub format_total: usize,
    pub tipe_per_kolom: Vec<(String, Vec<usize>)>,
    pub tipe_total: usize,
    pub invalid_per_kolom: Vec<(String, Vec<usize>)>,
    pub invalid_total: usize,
    pub total_kesalahan: usize,
}

/// Replikasi `periksa_data` dari app.py.
///
/// Satu pass utama atas semua baris: tiap sel hanya dihitung dan di-parse
/// sekali, lalu hasilnya dipakai ulang untuk semua pemeriksaan. Kunci
/// duplikat berupa tuple pinjaman `(&str, &str, &str, &str)` dari keempat
/// kolom mentah, jadi deteksi duplikat tidak mengalokasikan String sama
/// sekali per baris: tuple pinjaman bisa dipakai sebagai kunci HashSet dan
/// HashMap karena `&str` sudah mengimplementasikan `Hash` dan `Eq`, dan
/// keempat pinjaman itu hidup selama `baris` masih ada, yaitu selama
/// fungsi ini berjalan.
pub fn periksa_data(baris: &[Baris]) -> Laporan {
    // Hitungan per kolom: kosong, terisi, dan bisa di-parse jadi angka.
    let mut missing = [0usize; 4];
    let mut terisi = [0usize; 4];
    let mut bisa_parse = [0usize; 4];
    // Hasil parse tiap sel, satu kali per sel, dipakai ulang untuk tipe
    // dan invalid tanpa parse ulang.
    let mut parsed: Vec<[Option<f64>; 4]> = Vec::with_capacity(baris.len());

    // Duplikat: kunci pinjaman, tanpa clone String per baris.
    let mut terlihat: HashSet<(&str, &str, &str, &str)> = HashSet::new();
    let mut duplikat_baris: Vec<usize> = Vec::new();
    let mut grup_kunci: HashMap<(&str, &str, &str, &str), Vec<usize>> = HashMap::new();

    // Pengelompokan format per kolom: bentuk mentah disimpan sebagai
    // pinjaman &str, kunci normalisasi hanya dialokasikan sekali per
    // bentuk berbeda, dan urutan kemunculan pertama dicatat.
    let mut format_map: [HashMap<String, Vec<&str>>; 4] = Default::default();
    let mut format_urutan: [Vec<String>; 4] = Default::default();

    for (i, b) in baris.iter().enumerate() {
        // Empat sel mentah sebagai pinjaman, tanpa clone.
        let sel: [&str; 4] = [
            b.provinsi.as_str(),
            b.fasilitas.as_str(),
            b.sdm.as_str(),
            b.jumlah.as_str(),
        ];
        let mut hasil_parse = [None; 4];
        for (c, &nilai) in sel.iter().enumerate() {
            if nilai.trim().is_empty() {
                missing[c] += 1;
                continue;
            }
            terisi[c] += 1;
            let p = parse_angka(nilai);
            if p.is_some() {
                bisa_parse[c] += 1;
            }
            hasil_parse[c] = p;
            // Kunci format dihitung sekali per sel teks tidak kosong.
            let kunci = kunci_format(nilai);
            if !format_map[c].contains_key(kunci.as_str()) {
                format_urutan[c].push(kunci.clone());
            }
            let daftar = format_map[c].entry(kunci).or_default();
            if !daftar.contains(&nilai) {
                daftar.push(nilai);
            }
        }
        parsed.push(hasil_parse);

        // Duplikat dari keempat kolom mentah sebagai tuple pinjaman.
        let kunci_dup = (sel[0], sel[1], sel[2], sel[3]);
        if !terlihat.insert(kunci_dup) {
            duplikat_baris.push(i);
        }
        grup_kunci.entry(kunci_dup).or_default().push(i);
    }

    let mut duplikat_grup_baris: Vec<usize> = grup_kunci
        .values()
        .filter(|v| v.len() > 1)
        .flat_map(|v| v.iter().copied())
        .collect();
    duplikat_grup_baris.sort_unstable();

    // Kolom numerik dihitung sekali per kolom dari hitungan pass utama,
    // tanpa pass tambahan atas baris.
    let numerik =
        |c: usize| -> bool { terisi[c] > 0 && bisa_parse[c] as f64 / terisi[c] as f64 >= 0.8 };

    // Grup format: hanya kolom non-numerik, hanya kunci dengan lebih dari
    // satu bentuk mentah berbeda. String milik sendiri (kunci dan bentuk)
    // baru dibuat di sini, di akhir.
    let mut format_grup: Vec<GrupFormat> = Vec::new();
    for c in 0..4 {
        if numerik(c) {
            continue;
        }
        for kunci in std::mem::take(&mut format_urutan[c]) {
            let bentuk_pinjaman = &format_map[c][&kunci];
            if bentuk_pinjaman.len() > 1 {
                let mut bentuk: Vec<String> =
                    bentuk_pinjaman.iter().map(|s| s.to_string()).collect();
                bentuk.sort();
                format_grup.push(GrupFormat {
                    kolom: KOLOM[c].to_string(),
                    kunci,
                    bentuk,
                });
            }
        }
    }
    let format_total = format_grup.len();

    // Tipe dan invalid diturunkan dari hasil parse yang tersimpan, tanpa
    // parse ulang.
    let mut tipe_per_kolom: Vec<(String, Vec<usize>)> = Vec::new();
    let mut tipe_total = 0usize;
    let mut invalid_per_kolom: Vec<(String, Vec<usize>)> = Vec::new();
    let mut invalid_total = 0usize;
    for c in 0..4 {
        if !numerik(c) {
            continue;
        }
        let mut gagal: Vec<usize> = Vec::new();
        let mut negatif: Vec<usize> = Vec::new();
        for (i, b) in baris.iter().enumerate() {
            let nilai = b.nilai(KOLOM[c]);
            if !nilai.trim().is_empty() && parsed[i][c].is_none() {
                gagal.push(i);
            }
            if parsed[i][c].map(|n| n < 0.0).unwrap_or(false) {
                negatif.push(i);
            }
        }
        if !gagal.is_empty() {
            tipe_total += gagal.len();
            tipe_per_kolom.push((KOLOM[c].to_string(), gagal));
        }
        if !negatif.is_empty() {
            invalid_total += negatif.len();
            invalid_per_kolom.push((KOLOM[c].to_string(), negatif));
        }
    }

    let missing_per_kolom: Vec<(String, usize)> = KOLOM
        .iter()
        .enumerate()
        .map(|(c, k)| (k.to_string(), missing[c]))
        .collect();
    let missing_total: usize = missing.iter().sum();

    let total_kesalahan =
        missing_total + duplikat_baris.len() + format_total + tipe_total + invalid_total;

    Laporan {
        baris: baris.len(),
        kolom: KOLOM.iter().map(|k| k.to_string()).collect(),
        missing_per_kolom,
        missing_total,
        duplikat: duplikat_baris.len(),
        duplikat_baris,
        duplikat_grup_baris,
        format_grup,
        format_total,
        tipe_per_kolom,
        tipe_total,
        invalid_per_kolom,
        invalid_total,
        total_kesalahan,
    }
}

/// Replikasi `rapikan_teks` dari app.py: kapitalisasi tiap kata, tapi
/// pertahankan singkatan huruf besar (DI, DKI, NTT) yang panjangnya <= 3.
pub fn rapikan_teks(nilai: &str) -> String {
    let mut hasil: Vec<String> = Vec::new();
    for kata in nilai.split_whitespace() {
        let huruf = kata.chars().filter(|c| c.is_alphabetic()).count();
        let semua_besar = huruf > 0
            && kata
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| c.is_uppercase());
        if semua_besar && kata.chars().count() <= 3 {
            hasil.push(kata.to_string());
        } else {
            let mut chars = kata.chars();
            let pertama = chars
                .next()
                .map(|c| c.to_uppercase().collect::<String>())
                .unwrap_or_default();
            let sisa: String = chars.flat_map(|c| c.to_lowercase()).collect();
            hasil.push(format!("{pertama}{sisa}"));
        }
    }
    hasil.join(" ")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategiMissing {
    Hapus,
    Nol,
    Median,
}

impl StrategiMissing {
    pub fn dari_teks(teks: &str) -> Self {
        match teks.trim().to_lowercase().as_str() {
            "nol" | "isi dengan 0" | "0" => StrategiMissing::Nol,
            "median" | "isi dengan median / nilai paling sering muncul" => StrategiMissing::Median,
            _ => StrategiMissing::Hapus,
        }
    }
}

fn format_angka(v: f64) -> String {
    if v == v.trunc() {
        format!("{v:.1}")
    } else {
        let s = format!("{v}");
        s
    }
}

fn median(nilai: &mut [f64]) -> Option<f64> {
    if nilai.is_empty() {
        return None;
    }
    nilai.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let tengah = nilai.len() / 2;
    if nilai.len() % 2 == 1 {
        Some(nilai[tengah])
    } else {
        Some((nilai[tengah - 1] + nilai[tengah]) / 2.0)
    }
}

fn modus(baris: &[Baris], kolom: &str) -> Option<String> {
    let mut hitung: HashMap<String, usize> = HashMap::new();
    let mut urutan: Vec<String> = Vec::new();
    for b in baris {
        let v = b.nilai(kolom);
        if v.trim().is_empty() {
            continue;
        }
        if !hitung.contains_key(v) {
            urutan.push(v.to_string());
        }
        *hitung.entry(v.to_string()).or_insert(0) += 1;
    }
    let mut terbaik: Option<String> = None;
    let mut terbaik_n = 0usize;
    for v in urutan {
        let n = hitung[&v];
        if n > terbaik_n {
            terbaik_n = n;
            terbaik = Some(v);
        }
    }
    terbaik
}

/// Replikasi `bersihkan_data` dari app.py, dengan urutan yang sama:
/// hapus duplikat, seragamkan format, ubah teks jadi angka (gagal -> kosong),
/// negatif -> kosong, lalu tangani nilai kosong sesuai strategi.
pub fn bersihkan_data(baris: &[Baris], strategi: StrategiMissing) -> (Vec<Baris>, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let mut data: Vec<Baris> = baris.to_vec();

    let mut terlihat: HashSet<Vec<String>> = HashSet::new();
    let mut tanpa_dup: Vec<Baris> = Vec::new();
    for b in data.iter() {
        if terlihat.insert(b.sebagai_vec()) {
            tanpa_dup.push(b.clone());
        }
    }
    let n_dup = data.len() - tanpa_dup.len();
    data = tanpa_dup;
    if n_dup > 0 {
        log.push(format!("Menghapus {n_dup} baris duplikat."));
    } else {
        log.push("Tidak ada baris duplikat.".to_string());
    }

    let kolom_num: Vec<&str> = KOLOM
        .iter()
        .copied()
        .filter(|k| kolom_numerik(&data, k))
        .collect();

    let mut diperbaiki_format = 0usize;
    for kolom in KOLOM {
        if kolom_num.contains(&kolom) {
            continue;
        }
        for b in data.iter_mut() {
            let lama = b.nilai(kolom).to_string();
            if lama.trim().is_empty() {
                continue;
            }
            let baru = rapikan_teks(&lama);
            if baru != lama {
                diperbaiki_format += 1;
            }
            b.set_nilai(kolom, baru);
        }
    }
    if diperbaiki_format > 0 {
        log.push(format!(
            "Menyeragamkan format {diperbaiki_format} nilai teks (kapitalisasi dan spasi)."
        ));
    } else {
        log.push("Format teks sudah konsisten.".to_string());
    }

    for kolom in &kolom_num {
        let mut gagal = 0usize;
        for b in data.iter_mut() {
            let v = b.nilai(kolom).to_string();
            if !v.trim().is_empty() && parse_angka(&v).is_none() {
                gagal += 1;
                b.set_nilai(kolom, String::new());
            }
        }
        if gagal > 0 {
            log.push(format!(
                "Mengubah {gagal} nilai teks di kolom {kolom} menjadi kosong (tidak bisa diubah jadi angka)."
            ));
        }
    }

    for kolom in &kolom_num {
        let mut n_neg = 0usize;
        for b in data.iter_mut() {
            let v = b.nilai(kolom).to_string();
            if parse_angka(&v).map(|n| n < 0.0).unwrap_or(false) {
                n_neg += 1;
                b.set_nilai(kolom, String::new());
            }
        }
        if n_neg > 0 {
            log.push(format!(
                "Mengubah {n_neg} nilai negatif di kolom {kolom} menjadi kosong."
            ));
        }
    }

    let n_missing: usize = data
        .iter()
        .flat_map(|b| b.sebagai_vec())
        .filter(|v| v.trim().is_empty())
        .count();
    if n_missing > 0 {
        match strategi {
            StrategiMissing::Hapus => {
                let sebelum = data.len();
                data.retain(|b| b.sebagai_vec().iter().all(|v| !v.trim().is_empty()));
                log.push(format!(
                    "Menghapus {} baris yang masih punya nilai kosong.",
                    sebelum - data.len()
                ));
            }
            StrategiMissing::Nol => {
                for b in data.iter_mut() {
                    for kolom in KOLOM {
                        if b.nilai(kolom).trim().is_empty() {
                            if kolom_num.contains(&kolom) {
                                b.set_nilai(kolom, "0.0".to_string());
                            } else {
                                b.set_nilai(kolom, "Tidak diketahui".to_string());
                            }
                        }
                    }
                }
                log.push(format!(
                    "Mengisi {n_missing} nilai kosong dengan 0 (kolom angka) atau 'Tidak diketahui' (kolom teks)."
                ));
            }
            StrategiMissing::Median => {
                let mut medians: HashMap<String, String> = HashMap::new();
                let mut modes: HashMap<String, String> = HashMap::new();
                for kolom in &kolom_num {
                    let mut angka: Vec<f64> = data
                        .iter()
                        .filter_map(|b| parse_angka(b.nilai(kolom)))
                        .collect();
                    if let Some(m) = median(&mut angka) {
                        medians.insert(kolom.to_string(), format_angka(m));
                    }
                }
                for kolom in KOLOM {
                    if !kolom_num.contains(&kolom)
                        && let Some(m) = modus(&data, kolom)
                    {
                        modes.insert(kolom.to_string(), m);
                    }
                }
                for b in data.iter_mut() {
                    for kolom in KOLOM {
                        if b.nilai(kolom).trim().is_empty() {
                            if let Some(m) = medians.get(kolom) {
                                b.set_nilai(kolom, m.clone());
                            } else if let Some(m) = modes.get(kolom) {
                                b.set_nilai(kolom, m.clone());
                            } else {
                                b.set_nilai(kolom, "Tidak diketahui".to_string());
                            }
                        }
                    }
                }
                log.push(format!(
                    "Mengisi {n_missing} nilai kosong dengan median (kolom angka) atau nilai paling sering muncul (kolom teks)."
                ));
            }
        }
    } else {
        log.push("Tidak ada nilai kosong.".to_string());
    }

    (data, log)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMMY: &str = include_str!("../data/data_dummy_kelompok1.csv");
    const ASLI: &str = include_str!("../data/data_asli_kelompok1.csv");

    #[test]
    fn dummy_mempunyai_31_kesalahan() {
        let baris = baca_csv(DUMMY).unwrap();
        assert_eq!(baris.len(), 348);
        let lap = periksa_data(&baris);
        assert_eq!(lap.missing_total, 8);
        assert_eq!(lap.duplikat, 6);
        assert_eq!(lap.format_total, 8);
        assert_eq!(lap.tipe_total, 5);
        assert_eq!(lap.invalid_total, 4);
        assert_eq!(lap.total_kesalahan, 31);
    }

    #[test]
    fn dummy_dibersihkan_jadi_325_baris_dan_nol_kesalahan() {
        let baris = baca_csv(DUMMY).unwrap();
        let (bersih, _log) = bersihkan_data(&baris, StrategiMissing::Hapus);
        assert_eq!(bersih.len(), 325);
        let lap = periksa_data(&bersih);
        assert_eq!(lap.missing_total, 0);
        assert_eq!(lap.duplikat, 0);
        assert_eq!(lap.format_total, 0);
        assert_eq!(lap.tipe_total, 0);
        assert_eq!(lap.invalid_total, 0);
        assert!(bersih.iter().any(|b| b.provinsi == "DI Yogyakarta"));
        assert!(bersih.iter().any(|b| b.provinsi == "DKI Jakarta"));
    }

    #[test]
    fn data_asli_bersih_tanpa_kesalahan() {
        let baris = baca_csv(ASLI).unwrap();
        assert_eq!(baris.len(), 342);
        let lap = periksa_data(&baris);
        assert_eq!(lap.total_kesalahan, 0);
    }

    #[test]
    fn rapikan_teks_mempertahankan_singkatan() {
        assert_eq!(rapikan_teks("GORONTALO"), "Gorontalo");
        assert_eq!(rapikan_teks("kalimantan barat"), "Kalimantan Barat");
        assert_eq!(rapikan_teks("DI Yogyakarta"), "DI Yogyakarta");
        assert_eq!(rapikan_teks("DKI Jakarta"), "DKI Jakarta");
        assert_eq!(rapikan_teks("NUSA TENGGARA TIMUR"), "Nusa Tenggara Timur");
        assert_eq!(rapikan_teks("Nusa Tenggara Timur"), "Nusa Tenggara Timur");
        assert_eq!(rapikan_teks("JABAR"), "Jabar");
        assert_eq!(rapikan_teks("NTT"), "NTT");
        assert_eq!(rapikan_teks("NTB"), "NTB");
    }

    #[test]
    fn format_terdeteksi_dari_beda_tulis_sama_arti() {
        let baris = vec![
            Baris::new(
                "Jawa Barat",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "10",
            ),
            Baris::new("JAWA BARAT", "Puskesmas", "Tenaga Psikologi Klinis", "5"),
            Baris::new(
                "Bali",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "7",
            ),
        ];
        let lap = periksa_data(&baris);
        assert_eq!(lap.format_total, 1);
        assert_eq!(lap.format_grup[0].bentuk, vec!["JAWA BARAT", "Jawa Barat"]);
    }

    #[test]
    fn tipe_dan_invalid_terdeteksi() {
        // Kolom Jumlah baru dianggap numerik kalau >= 80% nilai terisi bisa
        // jadi angka (aturan yang sama dengan Python). Delapan baris angka
        // bersih menjaga rasio itu, supaya "45 orang" dan "-3" terdeteksi.
        let mut baris: Vec<Baris> = (0..8)
            .map(|i| {
                Baris::new(
                    "Bali",
                    "Puskesmas",
                    "Tenaga Ahli Teknologi Laboratorium Medik",
                    &format!("{}", 10 + i),
                )
            })
            .collect();
        baris.push(Baris::new(
            "Bali",
            "Puskesmas",
            "Tenaga Ahli Teknologi Laboratorium Medik",
            "45 orang",
        ));
        baris.push(Baris::new(
            "Bali",
            "Rumah Sakit",
            "Tenaga Ahli Teknologi Laboratorium Medik",
            "-3",
        ));
        let lap = periksa_data(&baris);
        assert_eq!(lap.tipe_total, 1);
        assert_eq!(lap.invalid_total, 1);
        assert_eq!(lap.missing_total, 0);
    }

    #[test]
    fn duplikat_dihitung_sekali_per_baris_ganda() {
        let baris = vec![
            Baris::new(
                "Bali",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "10",
            ),
            Baris::new(
                "Bali",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "10",
            ),
            Baris::new(
                "Bali",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "10",
            ),
        ];
        let lap = periksa_data(&baris);
        assert_eq!(lap.duplikat, 2);
    }

    #[test]
    fn strategi_nol_mengisi_kosong_tanpa_menghapus_baris() {
        let baris = vec![
            Baris::new(
                "Bali",
                "Puskesmas",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "",
            ),
            Baris::new(
                "Bali",
                "Rumah Sakit",
                "Tenaga Ahli Teknologi Laboratorium Medik",
                "10",
            ),
        ];
        let (bersih, _log) = bersihkan_data(&baris, StrategiMissing::Nol);
        assert_eq!(bersih.len(), 2);
        assert_eq!(bersih[0].jumlah, "0.0");
        assert_eq!(periksa_data(&bersih).missing_total, 0);
    }

    #[test]
    fn csv_bulat_balik_tanpa_kehilangan_data() {
        let baris = baca_csv(ASLI).unwrap();
        let teks = tulis_csv(&baris);
        let lagi = baca_csv(&teks).unwrap();
        assert_eq!(lagi, baris);
    }

    #[test]
    fn xlsx_dibaca_dan_diperiksa_sama_dengan_csv() {
        let data = include_bytes!("../tests/fixtures/contoh.xlsx");
        let teks = xlsx_ke_csv(data).unwrap();
        let baris = baca_csv(&teks).unwrap();
        assert_eq!(baris.len(), 7);
        let lap = periksa_data(&baris);
        assert_eq!(lap.missing_total, 1);
        assert_eq!(lap.duplikat, 1);
        assert_eq!(lap.tipe_total, 1);
        assert_eq!(lap.invalid_total, 1);
        assert_eq!(lap.format_total, 0);
        assert_eq!(lap.total_kesalahan, 4);
    }

    #[test]
    fn header_tidak_lengkap_ditolak() {
        assert!(baca_csv("Provinsi,Jumlah\nBali,10\n").is_err());
    }
}
