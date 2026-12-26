use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use super::media_store::{MAX_IMAGE_BYTES, sniff};
use super::workbook::{read_sheet, template_with_image};
use crate::backend::content::application::ImportFile;
use crate::shared::AppError;

const MAX_ENTRIES: usize = 1000;
const MAX_SHEET_BYTES: u64 = 5 * 1024 * 1024;
/// Batas isi setelah diekstrak, supaya ZIP kecil yang mengembang raksasa tidak menghabiskan memori.
const MAX_UNPACKED_BYTES: usize = 100 * 1024 * 1024;

/// XLSX sebenarnya juga ZIP. Yang membedakan adalah daftar isi khas Office di dalamnya.
pub fn read_import(bytes: Vec<u8>) -> Result<ImportFile, AppError> {
    if bytes.starts_with(b"PK")
        && let Ok(archive) = ZipArchive::new(Cursor::new(bytes.as_slice()))
        && archive.index_for_name("[Content_Types].xml").is_none()
    {
        return read_package(archive);
    }
    if bytes.len() as u64 > MAX_SHEET_BYTES {
        return Err(AppError::invalid("Ukuran file Excel atau CSV maksimal 5 MB."));
    }
    Ok(ImportFile {
        sheet: read_sheet(bytes)?,
        images: BTreeMap::new(),
    })
}

fn read_package(mut archive: ZipArchive<Cursor<&[u8]>>) -> Result<ImportFile, AppError> {
    if archive.len() > MAX_ENTRIES {
        return Err(AppError::invalid(format!("ZIP maksimal berisi {MAX_ENTRIES} file.")));
    }
    let (mut sheet, mut images, mut problems, mut unpacked) = (None, BTreeMap::new(), Vec::new(), 0);
    for index in 0..archive.len() {
        let unreadable =
            |_| AppError::invalid("ZIP tidak bisa dibaca. Pastikan tidak rusak dan tidak memakai password.");
        let mut entry = archive.by_index(index).map_err(unreadable)?;
        let path = entry.name().map_err(unreadable)?.replace('\\', "/");
        let name = path.rsplit('/').next().unwrap_or_default().trim().to_lowercase();
        // macOS menyelipkan salinan tersembunyi dari setiap file.
        if entry.is_dir() || name.starts_with('.') || path.starts_with("__MACOSX/") {
            continue;
        }
        let limit = match name.rsplit('.').next().unwrap_or_default() {
            "csv" | "xlsx" => MAX_SHEET_BYTES,
            "png" | "jpg" | "jpeg" | "webp" => MAX_IMAGE_BYTES,
            _ => continue,
        };
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| AppError::invalid(format!("{name} di dalam ZIP tidak bisa dibaca.")))?;
        unpacked += bytes.len();
        if unpacked > MAX_UNPACKED_BYTES {
            return Err(AppError::invalid("Isi ZIP setelah diekstrak maksimal 100 MB."));
        }
        if bytes.len() as u64 > limit {
            problems.push(format!("{name} melebihi {} MB.", limit / 1024 / 1024));
        } else if limit == MAX_SHEET_BYTES {
            if sheet.replace(bytes).is_some() {
                return Err(AppError::invalid("ZIP harus berisi satu file CSV atau Excel saja."));
            }
        } else if sniff(&bytes).is_none() {
            problems.push(format!("{name} bukan gambar PNG, JPG, atau WebP yang sah."));
        } else if images.insert(name.clone(), bytes).is_some() {
            problems.push(format!("Ada dua gambar bernama {name}. Pakai nama yang berbeda."));
        }
    }
    if !problems.is_empty() {
        problems.truncate(20);
        return Err(AppError::Invalid(problems));
    }
    let sheet = sheet.ok_or_else(|| AppError::invalid("ZIP tidak berisi file CSV atau Excel."))?;
    Ok(ImportFile {
        sheet: read_sheet(sheet)?,
        images,
    })
}

const SAMPLE_IMAGE: &[u8] = include_bytes!("../../../../resources/samples/contoh-grafik.png");
const GUIDE: &str = include_str!("../../../../resources/samples/BACA-DULU.txt");

/// Contoh siap pakai: satu file soal dan folder gambar.
pub fn template_zip() -> Result<Vec<u8>, AppError> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let sheet = template_with_image("contoh-grafik.png").map_err(AppError::system)?;
    for (name, bytes) in [
        ("soal.csv", sheet.as_slice()),
        ("gambar/contoh-grafik.png", SAMPLE_IMAGE),
        ("BACA-DULU.txt", GUIDE.as_bytes()),
    ] {
        archive
            .start_file(name, SimpleFileOptions::default())
            .map_err(AppError::system)?;
        archive.write_all(bytes).map_err(AppError::system)?;
    }
    Ok(archive.finish().map_err(AppError::system)?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::content::application::parse_rows;
    use crate::backend::content::domain::SubtestType;
    use crate::backend::content::infrastructure::template;

    fn package(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in files {
            archive.start_file(*name, SimpleFileOptions::default()).unwrap();
            archive.write_all(bytes).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }

    #[test]
    fn template_zip_bisa_diimport_lagi() {
        let file = read_import(template_zip().unwrap()).unwrap();
        assert_eq!(file.images.len(), 1);
        let (preview, accepted) = parse_rows(&file, &[SubtestType::Pu, SubtestType::Pk, SubtestType::Lip]);
        assert_eq!((preview.valid, preview.invalid, preview.images), (5, 0, 1));
        assert_eq!(accepted[0].image(), Some("contoh-grafik.png"));
    }

    #[test]
    fn excel_biasa_tidak_dikira_paket_gambar() {
        let file = read_import(template().unwrap()).unwrap();
        assert!(file.images.is_empty());
        assert_eq!(file.sheet.rows.len(), 5);
    }

    #[test]
    fn gambar_yang_tidak_ada_dilaporkan_per_baris() {
        let sheet = template_with_image("hilang.png").unwrap();
        let file = read_import(package(&[("soal.csv", &sheet), ("lain.png", SAMPLE_IMAGE)])).unwrap();
        let (preview, _) = parse_rows(&file, &[SubtestType::Pu, SubtestType::Pk, SubtestType::Lip]);
        assert_eq!(preview.invalid, 1);
        assert!(preview.rows[0].problems[0].contains("hilang.png"));
        assert_eq!(preview.unused_images, ["lain.png"]);
    }

    #[test]
    fn paket_yang_salah_ditolak() {
        let sheet = template_with_image("").unwrap();
        for files in [
            vec![("gambar.png", SAMPLE_IMAGE)],
            vec![("a.csv", sheet.as_slice()), ("b.csv", sheet.as_slice())],
            vec![("a.csv", sheet.as_slice()), ("palsu.png", b"<svg/>".as_slice())],
            vec![
                ("a.csv", sheet.as_slice()),
                ("x/1.png", SAMPLE_IMAGE),
                ("y/1.PNG", SAMPLE_IMAGE),
            ],
        ] {
            assert!(read_import(package(&files)).is_err(), "{:?}", files[0].0);
        }
    }

    #[test]
    fn salinan_tersembunyi_macos_diabaikan() {
        let sheet = template_with_image("").unwrap();
        let file = read_import(package(&[
            ("soal.csv", &sheet),
            ("__MACOSX/._soal.csv", b"x"),
            (".DS_Store", b"x"),
        ]));
        assert!(file.unwrap().images.is_empty());
    }
}
