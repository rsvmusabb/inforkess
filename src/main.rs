use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Multipart, Query, multipart::Field},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use inforkesrust::{
    dummy::{PermintaanDummy, buat_dummy},
    logic::{
        Baris, Laporan, StrategiMissing, baca_csv, bersihkan_data, header_csv, periksa_data,
        terapkan_pemetaan, tulis_csv, xlsx_header, xlsx_ke_csv_pemetaan,
    },
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, net::SocketAddr};
use tower_http::compression::CompressionLayer;

const CONTOH_ASLI: &str = include_str!("../data/data_asli_kelompok1.csv");
const CONTOH_DUMMY: &str = include_str!("../data/data_dummy_kelompok1.csv");
const HALAMAN: &str = include_str!("../static/index.html");
const THREE_JS: &[u8] = include_bytes!("../static/three.min.js");

/// Batas ukuran satu file unggahan (CSV atau XLSX) dan body CSV mentah.
/// Sebelumnya batasnya hanya bawaan implisit Axum (2 MiB untuk seluruh
/// body), tanpa batas per-file yang eksplisit dan tanpa pesan galat yang
/// jelas. Data contoh hanya sekitar 21 KiB (342 baris), jadi 5 MiB memberi
/// ruang yang sangat longgar untuk data kelas nyata, sambil menahan
/// unggahan raksasa yang membebani memori server (aplikasi ini dibuka ke
/// publik lewat tunnel, tanpa autentikasi).
const BATAS_UNGGAHAN_BYTES: usize = 5 * 1024 * 1024;
/// Batas field teks multipart pendamping (`pemetaan`, `strategi`):
/// isinya JSON kecil atau satu kata, jadi 256 KiB sudah berlebih.
const BATAS_FIELD_TEKS_BYTES: usize = 256 * 1024;
/// Batas total body request unggahan: file maksimum ditambah ruang
/// untuk field teks pendamping dan overhead multipart.
const BATAS_BODY_BYTES: usize = BATAS_UNGGAHAN_BYTES + BATAS_FIELD_TEKS_BYTES;

#[derive(Serialize)]
struct HasilPeriksa {
    laporan: Laporan,
    baris: Vec<Baris>,
}

#[derive(Serialize)]
struct HasilBersih {
    sebelum: Laporan,
    sesudah: Laporan,
    log: Vec<String>,
    baris_bersih: Vec<Baris>,
    csv_bersih: String,
}

#[derive(Serialize)]
struct HasilDummy {
    baris: Vec<Baris>,
    dokumentasi: Vec<String>,
    csv: String,
    laporan: Laporan,
}

#[derive(Deserialize)]
struct MintaDummy {
    missing: Option<usize>,
    duplikat: Option<usize>,
    format: Option<usize>,
    tipe: Option<usize>,
    invalid: Option<usize>,
    seed: Option<u64>,
}

fn galat(pesan: String) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({ "error": pesan })),
    )
}

fn galat_terlalu_besar(pesan: String) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::PAYLOAD_TOO_LARGE,
        Json(serde_json::json!({ "error": pesan })),
    )
}

/// Tambahkan satu potongan data ke buffer, tetapi tolak potongan yang
/// membuat totalnya melewati `batas`. Buffer tidak berubah bila ditolak,
/// jadi pemanggil bisa berhenti membaca sebelum memori membengkak.
fn tambah_chunk_terbatas(data: &mut Vec<u8>, chunk: &[u8], batas: usize) -> Result<(), String> {
    if data.len().saturating_add(chunk.len()) > batas {
        return Err(format!("Ukuran melebihi batas {batas} byte."));
    }
    data.extend_from_slice(chunk);
    Ok(())
}

/// Baca satu field multipart potongan demi potongan dan berhenti dengan
/// HTTP 413 begitu ukurannya melewati `batas`, tanpa menampung seluruh
/// file raksasa di memori lebih dulu.
async fn baca_field_terbatas(
    mut field: Field<'_>,
    batas: usize,
    label: &str,
) -> Result<Vec<u8>, (StatusCode, Json<serde_json::Value>)> {
    let mut data: Vec<u8> = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(|e| galat(e.to_string()))? {
        tambah_chunk_terbatas(&mut data, &chunk[..], batas).map_err(|_| {
            galat_terlalu_besar(format!(
                "{label} melebihi batas ukuran yang diizinkan."
            ))
        })?;
    }
    Ok(data)
}

/// Baca field teks multipart dengan batas ukuran, lalu pastikan isinya
/// teks UTF-8 yang valid.
async fn baca_teks_field_terbatas(
    field: Field<'_>,
    batas: usize,
    label: &str,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    let bytes = baca_field_terbatas(field, batas, label).await?;
    String::from_utf8(bytes).map_err(|_| galat(format!("{label} bukan teks UTF-8 yang valid.")))
}

fn periksa_dari_teks(teks: &str) -> Result<HasilPeriksa, String> {
    if teks.len() > BATAS_UNGGAHAN_BYTES {
        return Err("Isi CSV melebihi batas unggahan 5 MiB.".to_string());
    }
    let baris = baca_csv(teks)?;
    let laporan = periksa_data(&baris);
    Ok(HasilPeriksa { laporan, baris })
}

fn bersihkan_dari_teks(teks: &str, strategi: StrategiMissing) -> Result<HasilBersih, String> {
    if teks.len() > BATAS_UNGGAHAN_BYTES {
        return Err("Isi CSV melebihi batas unggahan 5 MiB.".to_string());
    }
    let baris = baca_csv(teks)?;
    let sebelum = periksa_data(&baris);
    let (bersih, log) = bersihkan_data(&baris, strategi);
    let sesudah = periksa_data(&bersih);
    Ok(HasilBersih {
        sebelum,
        sesudah,
        log,
        csv_bersih: tulis_csv(&bersih),
        baris_bersih: bersih,
    })
}

async fn halaman_utama() -> Response {
    ([(header::CACHE_CONTROL, "no-cache")], Html(HALAMAN)).into_response()
}

async fn kesehatan() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "inforkesrust",
        "versi": env!("CARGO_PKG_VERSION"),
    }))
}

async fn contoh_asli() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"data_asli_kelompok1.csv\"",
            ),
        ],
        CONTOH_ASLI,
    )
        .into_response()
}

async fn contoh_dummy() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"data_dummy_kelompok1.csv\"",
            ),
        ],
        CONTOH_DUMMY,
    )
        .into_response()
}

#[derive(Serialize)]
struct HasilKolom {
    kolom: Vec<String>,
}

/// Baca field teks "pemetaan" dari multipart: objek JSON
/// {"Nama Kolom Sumber": "Kolom Standar", ...}.
fn baca_pemetaan(teks: &str) -> Result<HashMap<String, String>, String> {
    serde_json::from_str(teks)
        .map_err(|_| "Field pemetaan bukan objek JSON yang valid.".to_string())
}

/// File yang diunggah: .xlsx dibaca lewat calamine, selain itu dibaca
/// sebagai teks (CSV). Dipakai handler multipart. Pemetaan diterapkan
/// sebelum pemeriksaan kolom wajib: untuk .xlsx, nama header diganti
/// saat konversi; untuk CSV, baris header diganti setelah dibaca.
fn file_ke_teks(nama: &str, bytes: &[u8], pemetaan: &[(String, String)]) -> Result<String, String> {
    if nama.to_lowercase().ends_with(".xlsx") {
        xlsx_ke_csv_pemetaan(bytes, pemetaan)
    } else {
        let teks = String::from_utf8_lossy(bytes).into_owned();
        Ok(terapkan_pemetaan(&teks, pemetaan))
    }
}

async fn periksa_csv(
    teks: String,
) -> Result<Json<HasilPeriksa>, (StatusCode, Json<serde_json::Value>)> {
    periksa_dari_teks(&teks).map(Json).map_err(galat)
}

/// Kembalikan header (baris pertama) file yang diunggah, supaya
/// frontend bisa menampilkan panel Pemetaan Kolom untuk file Excel
/// yang nama headernya bukan kolom standar. Header dibaca tanpa
/// pemeriksaan kolom wajib, jadi file beralias tidak ditolak di sini.
async fn kolom_multipart(
    mut multi: Multipart,
) -> Result<Json<HasilKolom>, (StatusCode, Json<serde_json::Value>)> {
    let mut berkas: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = multi.next_field().await {
        if field.name() == Some("file") {
            let nama = field.file_name().unwrap_or("").to_string();
            let bytes = baca_field_terbatas(field, BATAS_UNGGAHAN_BYTES, "File unggahan").await?;
            berkas = Some((nama, bytes));
        }
    }
    match berkas {
        Some((nama, bytes)) => {
            let kolom = if nama.to_lowercase().ends_with(".xlsx") {
                xlsx_header(&bytes).map_err(galat)?
            } else {
                let teks = String::from_utf8_lossy(&bytes).into_owned();
                header_csv(&teks)
            };
            if kolom.is_empty() {
                return Err(galat("File tidak punya baris header.".to_string()));
            }
            Ok(Json(HasilKolom { kolom }))
        }
        None => Err(galat("Tidak ada file pada field 'file'.".to_string())),
    }
}

async fn periksa_multipart(
    mut multi: Multipart,
) -> Result<Json<HasilPeriksa>, (StatusCode, Json<serde_json::Value>)> {
    let mut berkas: Option<(String, Vec<u8>)> = None;
    let mut pemetaan: HashMap<String, String> = HashMap::new();
    while let Ok(Some(field)) = multi.next_field().await {
        match field.name() {
            Some("file") => {
                let nama = field.file_name().unwrap_or("").to_string();
                let bytes =
                    baca_field_terbatas(field, BATAS_UNGGAHAN_BYTES, "File unggahan").await?;
                berkas = Some((nama, bytes));
            }
            Some("pemetaan") => {
                let teks =
                    baca_teks_field_terbatas(field, BATAS_FIELD_TEKS_BYTES, "Field pemetaan")
                        .await?;
                pemetaan = baca_pemetaan(&teks).map_err(galat)?;
            }
            _ => {}
        }
    }
    match berkas {
        Some((nama, bytes)) => {
            let pasangan: Vec<(String, String)> = pemetaan
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let teks = file_ke_teks(&nama, &bytes, &pasangan).map_err(galat)?;
            periksa_dari_teks(&teks).map(Json).map_err(galat)
        }
        None => Err(galat("Tidak ada file pada field 'file'.".to_string())),
    }
}

async fn bersihkan_csv(
    Query(param): Query<HashMap<String, String>>,
    teks: String,
) -> Result<Json<HasilBersih>, (StatusCode, Json<serde_json::Value>)> {
    let strategi =
        StrategiMissing::dari_teks(param.get("strategi").map(|s| s.as_str()).unwrap_or("hapus"));
    bersihkan_dari_teks(&teks, strategi)
        .map(Json)
        .map_err(galat)
}

async fn bersihkan_multipart(
    mut multi: Multipart,
) -> Result<Json<HasilBersih>, (StatusCode, Json<serde_json::Value>)> {
    let mut berkas: Option<(String, Vec<u8>)> = None;
    let mut strategi = StrategiMissing::Hapus;
    let mut pemetaan: HashMap<String, String> = HashMap::new();
    while let Ok(Some(field)) = multi.next_field().await {
        match field.name() {
            Some("file") => {
                let nama = field.file_name().unwrap_or("").to_string();
                let bytes =
                    baca_field_terbatas(field, BATAS_UNGGAHAN_BYTES, "File unggahan").await?;
                berkas = Some((nama, bytes));
            }
            Some("strategi") => {
                let teks =
                    baca_teks_field_terbatas(field, BATAS_FIELD_TEKS_BYTES, "Field strategi")
                        .await?;
                strategi = StrategiMissing::dari_teks(&teks);
            }
            Some("pemetaan") => {
                let teks =
                    baca_teks_field_terbatas(field, BATAS_FIELD_TEKS_BYTES, "Field pemetaan")
                        .await?;
                pemetaan = baca_pemetaan(&teks).map_err(galat)?;
            }
            _ => {}
        }
    }
    match berkas {
        Some((nama, bytes)) => {
            let pasangan: Vec<(String, String)> = pemetaan
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let teks = file_ke_teks(&nama, &bytes, &pasangan).map_err(galat)?;
            bersihkan_dari_teks(&teks, strategi)
                .map(Json)
                .map_err(galat)
        }
        None => Err(galat("Tidak ada file pada field 'file'.".to_string())),
    }
}

async fn bersihkan_contoh_csv(
    Query(param): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let contoh = param.get("contoh").map(|s| s.as_str()).unwrap_or("dummy");
    let teks = if contoh == "asli" {
        CONTOH_ASLI
    } else {
        CONTOH_DUMMY
    };
    let strategi =
        StrategiMissing::dari_teks(param.get("strategi").map(|s| s.as_str()).unwrap_or("hapus"));
    let hasil = bersihkan_dari_teks(teks, strategi).map_err(galat)?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"data_bersih_kelompok1.csv\"",
            ),
        ],
        hasil.csv_bersih,
    )
        .into_response())
}

/// Data contoh yang sudah dibersihkan, sebagai JSON (dipakai Dashboard M14
/// dan Laporan Analisis). Sama seperti /api/bersihkan-contoh, tapi hasilnya
/// JSON HasilBersih, bukan file CSV.
async fn bersihkan_contoh_json(
    Query(param): Query<HashMap<String, String>>,
) -> Result<Json<HasilBersih>, (StatusCode, Json<serde_json::Value>)> {
    let contoh = param.get("contoh").map(|s| s.as_str()).unwrap_or("dummy");
    let teks = if contoh == "asli" {
        CONTOH_ASLI
    } else {
        CONTOH_DUMMY
    };
    let strategi =
        StrategiMissing::dari_teks(param.get("strategi").map(|s| s.as_str()).unwrap_or("hapus"));
    bersihkan_dari_teks(teks, strategi).map(Json).map_err(galat)
}

async fn buat_dummy_api(
    Json(minta): Json<MintaDummy>,
) -> Result<Json<HasilDummy>, (StatusCode, Json<serde_json::Value>)> {
    let asli = baca_csv(CONTOH_ASLI).map_err(galat)?;
    let d = PermintaanDummy {
        missing: minta.missing.unwrap_or(8),
        duplikat: minta.duplikat.unwrap_or(6),
        format: minta.format.unwrap_or(8),
        tipe: minta.tipe.unwrap_or(5),
        invalid: minta.invalid.unwrap_or(4),
        seed: minta.seed.unwrap_or(42),
    };
    if d.missing + d.duplikat + d.format + d.tipe + d.invalid > asli.len() {
        return Err(galat(
            "Jumlah kesalahan yang diminta melebihi jumlah baris data asli (342).".to_string(),
        ));
    }
    let (baris, dokumentasi) = buat_dummy(&asli, d);
    let laporan = periksa_data(&baris);
    Ok(Json(HasilDummy {
        csv: tulis_csv(&baris),
        baris,
        dokumentasi,
        laporan,
    }))
}

async fn three_js() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        THREE_JS,
    )
        .into_response()
}

#[tokio::main]
async fn main() {
    // Route unggahan dibatasi total body-nya secara eksplisit; handler
    // multipart juga berhenti membaca begitu satu file melewati
    // BATAS_UNGGAHAN_BYTES, jadi batasnya ditegakkan saat streaming.
    let unggahan = Router::new()
        .route("/api/periksa-csv", post(periksa_csv))
        .route("/api/periksa", post(periksa_multipart))
        .route("/api/kolom", post(kolom_multipart))
        .route("/api/bersihkan-csv", post(bersihkan_csv))
        .route("/api/bersihkan", post(bersihkan_multipart))
        .route_layer(DefaultBodyLimit::max(BATAS_BODY_BYTES));

    let app = Router::new()
        .route("/", get(halaman_utama))
        .route("/static/three.min.js", get(three_js))
        .route("/health", get(kesehatan))
        .route("/api/contoh/asli", get(contoh_asli))
        .route("/api/contoh/dummy", get(contoh_dummy))
        .merge(unggahan)
        .route("/api/bersihkan-contoh", get(bersihkan_contoh_csv))
        .route("/api/bersihkan-contoh-json", get(bersihkan_contoh_json))
        .route("/api/dummy", post(buat_dummy_api))
        .layer(CompressionLayer::new());

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8502);
    let alamat = SocketAddr::from(([0, 0, 0, 0], port));
    println!("inforkesrust jalan di http://{alamat}");
    let listener = tokio::net::TcpListener::bind(alamat).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contoh_json_dummy_dibersihkan_jadi_325_baris() {
        let hasil = bersihkan_dari_teks(CONTOH_DUMMY, StrategiMissing::Hapus).unwrap();
        assert_eq!(hasil.sebelum.total_kesalahan, 31);
        assert_eq!(hasil.baris_bersih.len(), 325);
        assert_eq!(hasil.sesudah.total_kesalahan, 0);
        assert!(!hasil.csv_bersih.is_empty());
        assert!(!hasil.log.is_empty());
    }

    #[test]
    fn batas_unggahan_lima_mib_dan_body_lebih_besar() {
        assert_eq!(BATAS_UNGGAHAN_BYTES, 5 * 1024 * 1024);
        assert!(BATAS_BODY_BYTES > BATAS_UNGGAHAN_BYTES);
    }

    #[test]
    fn chunk_tepat_di_batas_diterima() {
        let mut data: Vec<u8> = Vec::new();
        assert!(tambah_chunk_terbatas(&mut data, &[0_u8; 4], 4).is_ok());
        assert_eq!(data.len(), 4);
    }

    #[test]
    fn chunk_melewati_batas_ditolak_tanpa_menambah_data() {
        let mut data: Vec<u8> = vec![1, 2, 3];
        assert!(tambah_chunk_terbatas(&mut data, &[4, 5], 4).is_err());
        assert_eq!(data, vec![1, 2, 3]);
    }

    #[test]
    fn teks_melewati_batas_unggahan_ditolak() {
        let besar = "x".repeat(BATAS_UNGGAHAN_BYTES + 1);
        assert!(periksa_dari_teks(&besar).is_err());
        assert!(bersihkan_dari_teks(&besar, StrategiMissing::Hapus).is_err());
    }

    #[test]
    fn contoh_json_asli_tetap_342_baris_bersih() {
        let hasil = bersihkan_dari_teks(CONTOH_ASLI, StrategiMissing::Hapus).unwrap();
        assert_eq!(hasil.sebelum.total_kesalahan, 0);
        assert_eq!(hasil.baris_bersih.len(), 342);
        assert_eq!(hasil.sesudah.total_kesalahan, 0);
    }
}
