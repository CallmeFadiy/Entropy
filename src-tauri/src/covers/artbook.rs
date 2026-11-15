use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use image::{DynamicImage, ImageFormat, RgbImage};
use lopdf::xobject::PdfImage;
use lopdf::Document;
use walkdir::WalkDir;

#[derive(Debug, thiserror::Error)]
pub enum ArtbookError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("pdf: {0}")]
    Pdf(String),
    #[error("no image found")]
    NoImage,
}

const MAX_ARTBOOK_BYTES: u64 = 200 * 1024 * 1024;
const MAX_ENTRY_BYTES: u64 = 20 * 1024 * 1024;
const MAX_ARTBOOK_TIME: Duration = Duration::from_secs(8);
const KEYWORDS: [&str; 8] = [
    "artbook",
    "art book",
    "concept",
    "illustration",
    "sketch",
    "Р°СЂС‚Р±СѓРє",
    "Р°СЂС‚",
    "РёР»Р»СЋСЃС‚СЂР°С†",
];

pub fn find_artbook(game_dir: &Path) -> Option<PathBuf> {
    let mut best: Option<(usize, usize, PathBuf)> = None;
    for entry in WalkDir::new(game_dir)
        .max_depth(3)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            continue;
        };
        if !matches!(extension.to_lowercase().as_str(), "cbz" | "zip" | "pdf") {
            continue;
        }
        let Some(size) = entry.metadata().ok().map(|meta| meta.len()) else {
            continue;
        };
        if size > MAX_ARTBOOK_BYTES {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_lowercase();
        if !KEYWORDS.iter().any(|keyword| stem.contains(keyword)) {
            continue;
        }
        let depth = path.components().count();
        let length = path.as_os_str().len();
        let replace = best
            .as_ref()
            .map(|(best_depth, best_length, _)| (depth, length) < (*best_depth, *best_length))
            .unwrap_or(true);
        if replace {
            best = Some((depth, length, path.to_path_buf()));
        }
    }
    best.map(|(_, _, path)| path)
}

pub fn extract_artbook(path: &Path) -> Result<DynamicImage, ArtbookError> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();
    match extension.as_str() {
        "cbz" | "zip" => extract_from_zip(path),
        "pdf" => extract_from_pdf(path),
        _ => Err(ArtbookError::NoImage),
    }
}

fn extract_from_zip(path: &Path) -> Result<DynamicImage, ArtbookError> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path)?)?;
    let started = Instant::now();
    let mut best: Option<(u64, DynamicImage)> = None;

    for index in 0..archive.len() {
        if started.elapsed() > MAX_ARTBOOK_TIME {
            break;
        }
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name()?.to_lowercase();
        if name.contains("__macosx") || !is_image_name(&name) || entry.size() > MAX_ENTRY_BYTES {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let Ok(image) = image::load_from_memory(&bytes) else {
            continue;
        };
        let (width, height) = (image.width(), image.height());
        if width < 600 || height < 600 {
            continue;
        }
        let score = u64::from(width) * u64::from(height);
        if best.as_ref().map(|(best, _)| score > *best).unwrap_or(true) {
            best = Some((score, image));
        }
    }

    best.map(|(_, image)| image).ok_or(ArtbookError::NoImage)
}

fn extract_from_pdf(path: &Path) -> Result<DynamicImage, ArtbookError> {
    let document = Document::load(path).map_err(|err| ArtbookError::Pdf(err.to_string()))?;
    let started = Instant::now();
    let mut best: Option<(u64, DynamicImage)> = None;

    for page_id in document.get_pages().into_values().take(10) {
        if started.elapsed() > MAX_ARTBOOK_TIME {
            break;
        }
        let Ok(images) = document.get_page_images(page_id) else {
            continue;
        };
        for image in images {
            if started.elapsed() > MAX_ARTBOOK_TIME {
                break;
            }
            let Some(decoded) = decode_pdf_image(&image) else {
                continue;
            };
            let score = u64::from(decoded.width()) * u64::from(decoded.height());
            if best.as_ref().map(|(best, _)| score > *best).unwrap_or(true) {
                best = Some((score, decoded));
            }
        }
    }

    best.map(|(_, image)| image).ok_or(ArtbookError::NoImage)
}

fn decode_pdf_image(image: &PdfImage<'_>) -> Option<DynamicImage> {
    if image.width < 600 || image.height < 600 || image.bits_per_component != Some(8) {
        return None;
    }
    let filters: Vec<String> = image
        .filters
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|value| value.to_lowercase())
        .collect();
    if filters.iter().any(|filter| {
        matches!(
            filter.as_str(),
            "jpxdecode" | "ccittfaxdecode" | "jbig2decode"
        )
    }) {
        return None;
    }

    if image.content.starts_with(&[0xff, 0xd8]) {
        return image::load_from_memory_with_format(image.content, ImageFormat::Jpeg).ok();
    }

    let width = image.width as u32;
    let height = image.height as u32;
    let color_space = image
        .color_space
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_lowercase();

    let mut candidates = vec![image.content.to_vec()];
    if filters
        .iter()
        .any(|filter| filter == "flatedecode" || filter == "flate")
    {
        let mut decoded = Vec::new();
        let mut decoder = flate2::read::ZlibDecoder::new(image.content);
        if decoder.read_to_end(&mut decoded).is_ok() {
            candidates.push(decoded);
        }
    }

    for data in candidates {
        if color_space == "devicergb" || color_space == "rgb" {
            let expected = width as usize * height as usize * 3;
            if data.len() >= expected {
                let image = RgbImage::from_raw(width, height, data[..expected].to_vec())?;
                return Some(DynamicImage::ImageRgb8(image));
            }
        } else if color_space == "devicegray" || color_space == "gray" {
            let expected = width as usize * height as usize;
            if data.len() >= expected {
                let image = image::GrayImage::from_raw(width, height, data[..expected].to_vec())?;
                return Some(DynamicImage::ImageLuma8(image));
            }
        }
    }

    None
}

fn is_image_name(name: &str) -> bool {
    [".png", ".jpg", ".jpeg", ".webp"]
        .iter()
        .any(|extension| name.ends_with(extension))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Stream};
    use std::io::{Cursor, Write};
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_pixel(width, height, Rgb([180, 60, 90]));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn jpeg_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_pixel(width, height, Rgb([180, 60, 90]));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Jpeg).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn extracts_an_image_from_a_cbz() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Artbook.cbz");
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("cover.png", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&png_bytes(800, 1000)).unwrap();
        zip.finish().unwrap();

        let image = extract_artbook(&path).unwrap();
        assert_eq!((image.width(), image.height()), (800, 1000));
    }

    #[test]
    fn rejects_a_zip_without_images() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Artbook.zip");
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("readme.txt", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"no art").unwrap();
        zip.finish().unwrap();

        assert!(matches!(extract_artbook(&path), Err(ArtbookError::NoImage)));
    }

    #[test]
    fn extracts_a_jpeg_from_a_pdf() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Artbook.pdf");
        let jpeg = jpeg_bytes(800, 1000);

        let mut document = Document::with_version("1.5");
        let pages_id = document.new_object_id();
        let image_id = document.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => 800,
                "Height" => 1000,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Filter" => "DCTDecode",
            },
            jpeg,
        ));
        let resources_id = document.add_object(dictionary! {
            "XObject" => dictionary! { "Im0" => image_id },
        });
        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new(
                    "cm",
                    vec![
                        800.into(),
                        0.into(),
                        0.into(),
                        1000.into(),
                        0.into(),
                        0.into(),
                    ],
                ),
                Operation::new("Do", vec!["Im0".into()]),
                Operation::new("Q", vec![]),
            ],
        };
        let content_id =
            document.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 800.into(), 1000.into()],
            "Resources" => resources_id,
            "Contents" => content_id,
        });
        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        };
        document
            .objects
            .insert(pages_id, lopdf::Object::Dictionary(pages));
        let catalog_id = document.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        document.trailer.set("Root", catalog_id);
        document.save(&path).unwrap();

        let image = extract_artbook(&path).unwrap();
        assert_eq!((image.width(), image.height()), (800, 1000));
    }

    #[test]
    fn rejects_a_pdf_without_images() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Artbook.pdf");
        let mut document = Document::with_version("1.5");
        let pages_id = document.new_object_id();
        let page_id = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        });
        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        };
        document
            .objects
            .insert(pages_id, lopdf::Object::Dictionary(pages));
        let catalog_id = document.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        document.trailer.set("Root", catalog_id);
        document.save(&path).unwrap();

        assert!(matches!(extract_artbook(&path), Err(ArtbookError::NoImage)));
    }

    #[test]
    fn finds_an_artbook_by_name() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Artbook/Concept Art.pdf");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"pdf").unwrap();
        assert_eq!(find_artbook(tmp.path()).unwrap(), path);
    }
}
