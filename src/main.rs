use axum::{
    Json, Router,
    extract::{Multipart, Query},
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

fn periksa_dari_teks(teks: &str) -> Result<HasilPeriksa, String> {
    let baris = baca_csv(teks)?;
    let laporan = periksa_data(&baris);
    Ok(HasilPeriksa { laporan, baris })
}

fn bersihkan_dari_teks(teks: &str, strategi: StrategiMissing) -> Result<HasilBersih, String> {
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
            let bytes = field.bytes().await.map_err(|e| galat(e.to_string()))?;
            berkas = Some((nama, bytes.to_vec()));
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
                let bytes = field.bytes().await.map_err(|e| galat(e.to_string()))?;
                berkas = Some((nama, bytes.to_vec()));
            }
            Some("pemetaan") => {
                let teks = field.text().await.map_err(|e| galat(e.to_string()))?;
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
                let bytes = field.bytes().await.map_err(|e| galat(e.to_string()))?;
                berkas = Some((nama, bytes.to_vec()));
            }
            Some("strategi") => {
                let teks = field.text().await.map_err(|e| galat(e.to_string()))?;
                strategi = StrategiMissing::dari_teks(&teks);
            }
            Some("pemetaan") => {
                let teks = field.text().await.map_err(|e| galat(e.to_string()))?;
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

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(halaman_utama))
        .route("/health", get(kesehatan))
        .route("/api/contoh/asli", get(contoh_asli))
        .route("/api/contoh/dummy", get(contoh_dummy))
        .route("/api/periksa-csv", post(periksa_csv))
        .route("/api/periksa", post(periksa_multipart))
        .route("/api/kolom", post(kolom_multipart))
        .route("/api/bersihkan-csv", post(bersihkan_csv))
        .route("/api/bersihkan", post(bersihkan_multipart))
        .route("/api/bersihkan-contoh", get(bersihkan_contoh_csv))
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
