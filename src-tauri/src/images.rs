use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("image: {0}")]
    Decode(#[from] image::ImageError),
    #[error("cover is too large")]
    TooLarge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverFiles {
    pub cover: PathBuf,
    pub backdrop: PathBuf,
    pub accent: String,
}

const MAX_INPUT_BYTES: u64 = 20 * 1024 * 1024;
const MAX_INPUT_SIDE: u32 = 8_000;

pub fn find_local_cover(game_dir: &Path) -> Option<PathBuf> {
    const NAMES: [&str; 6] = ["cover", "folder", "poster", "boxart", "grid", "art"];
    const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

    let mut best: Option<(usize, u64, PathBuf)> = None;
    let entries = std::fs::read_dir(game_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_lowercase();
        if !EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }
        let Some(priority) = NAMES.iter().position(|name| *name == stem) else {
            continue;
        };
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        let replace = match &best {
            None => true,
            Some((best_priority, best_size, _)) => {
                priority < *best_priority || (priority == *best_priority && size > *best_size)
            }
        };
        if replace {
            best = Some((priority, size, path));
        }
    }
    best.map(|(_, _, path)| path)
}

pub fn import_cover(src: &Path, out_dir: &Path) -> Result<CoverFiles, ImageError> {
    let metadata = std::fs::metadata(src)?;
    if metadata.len() > MAX_INPUT_BYTES {
        return Err(ImageError::TooLarge);
    }

    let image = image::open(src)?;
    import_image(image, out_dir)
}

pub fn import_image(image: DynamicImage, out_dir: &Path) -> Result<CoverFiles, ImageError> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 || width > MAX_INPUT_SIDE || height > MAX_INPUT_SIDE {
        return Err(ImageError::TooLarge);
    }

    std::fs::create_dir_all(out_dir)?;
    let cover = image.resize_to_fill(600, 800, FilterType::Lanczos3);
    let cover_path = out_dir.join("cover.webp");
    let cover_temp = out_dir.join("cover.webp.tmp");
    cover.save_with_format(&cover_temp, ImageFormat::WebP)?;

    let backdrop = cover.resize_exact(64, 64, FilterType::Triangle);
    let backdrop = image::imageops::blur(&backdrop.to_rgb8(), 4.0);
    let backdrop_path = out_dir.join("backdrop.webp");
    let backdrop_temp = out_dir.join("backdrop.webp.tmp");
    DynamicImage::ImageRgb8(backdrop).save_with_format(&backdrop_temp, ImageFormat::WebP)?;

    std::fs::rename(&backdrop_temp, &backdrop_path)?;
    std::fs::rename(&cover_temp, &cover_path)?;

    Ok(CoverFiles {
        cover: cover_path,
        backdrop: backdrop_path,
        accent: accent_from_image(&cover),
    })
}

pub fn import_hero(image: DynamicImage, out_dir: &Path) -> Result<PathBuf, ImageError> {
    std::fs::create_dir_all(out_dir)?;
    let hero = image.resize_to_fill(1600, 900, FilterType::Lanczos3);
    let path = out_dir.join("hero.webp");
    let temp = out_dir.join("hero.webp.tmp");
    hero.save_with_format(&temp, ImageFormat::WebP)?;
    std::fs::rename(temp, &path)?;
    Ok(path)
}

pub fn import_logo(image: DynamicImage, out_dir: &Path) -> Result<PathBuf, ImageError> {
    std::fs::create_dir_all(out_dir)?;
    let logo = image.resize(800, 400, FilterType::Lanczos3);
    let path = out_dir.join("logo.png");
    let temp = out_dir.join("logo.png.tmp");
    logo.save_with_format(&temp, ImageFormat::Png)?;
    std::fs::rename(temp, &path)?;
    Ok(path)
}

pub fn remove_sgdb_art(out_dir: &Path) {
    for name in ["hero.webp", "logo.png"] {
        let _ = std::fs::remove_file(out_dir.join(name));
    }
}

pub fn accent_from_image(img: &DynamicImage) -> String {
    let small = img.resize_exact(32, 32, FilterType::Triangle).to_rgb8();
    let mut bins = [0.0_f32; 12];
    for pixel in small.pixels() {
        let (hue, saturation, lightness) = rgb_to_hsl(pixel[0], pixel[1], pixel[2]);
        if saturation < 0.25 || !(0.15..=0.85).contains(&lightness) {
            continue;
        }
        let bin = ((hue / 30.0).floor() as usize).min(11);
        bins[bin] += saturation + 0.5;
    }

    let Some((bin, _)) = bins.iter().enumerate().max_by(|left, right| {
        left.1
            .partial_cmp(right.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    }) else {
        return "#d9a441".into();
    };
    if bins[bin] == 0.0 {
        return "#d9a441".into();
    }

    let hue = bin as f32 * 30.0 + 15.0;
    let mut lightness = 0.62_f32;
    loop {
        let (red, green, blue) = hsl_to_rgb(hue, 0.70, lightness);
        let hex = format!("#{red:02x}{green:02x}{blue:02x}");
        if contrast_ratio(red, green, blue) >= 4.5 || lightness >= 0.86 {
            return hex;
        }
        lightness += 0.02;
    }
}

fn contrast_ratio(red: u8, green: u8, blue: u8) -> f32 {
    let luminance = relative_luminance(red, green, blue);
    (luminance + 0.05) / (0.004 + 0.05)
}

fn relative_luminance(red: u8, green: u8, blue: u8) -> f32 {
    fn channel(value: u8) -> f32 {
        let value = value as f32 / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue)
}

pub fn folder_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum()
}

fn rgb_to_hsl(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let red = red as f32 / 255.0;
    let green = green as f32 / 255.0;
    let blue = blue as f32 / 255.0;
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let lightness = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, lightness);
    }

    let delta = max - min;
    let saturation = if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let hue = if max == red {
        ((green - blue) / delta).rem_euclid(6.0) * 60.0
    } else if max == green {
        ((blue - red) / delta + 2.0) * 60.0
    } else {
        ((red - green) / delta + 4.0) * 60.0
    };
    (hue, saturation, lightness)
}

fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> (u8, u8, u8) {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let hue = hue.rem_euclid(360.0) / 60.0;
    let x = chroma * (1.0 - (hue.rem_euclid(2.0) - 1.0).abs());
    let (red, green, blue) = match hue as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = lightness - chroma / 2.0;
    (
        ((red + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((green + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((blue + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GenericImageView, Rgb, RgbImage};
    use std::fs;
    use tempfile::tempdir;

    fn solid_image(color: [u8; 3]) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_pixel(64, 64, Rgb(color)))
    }

    fn solid_png(path: &Path, width: u32, height: u32, color: [u8; 3]) {
        let image = RgbImage::from_pixel(width, height, Rgb(color));
        image.save(path).unwrap();
    }

    fn rgb(hex: &str) -> (u8, u8, u8) {
        let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
        (
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
        )
    }

    #[test]
    fn imports_cover_as_600x800_webp_and_backdrop_64() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("cover.png");
        solid_png(&src, 1200, 1200, [200, 40, 40]);
        let out = import_cover(&src, &tmp.path().join("covers/g1")).unwrap();
        assert_eq!(image::open(&out.cover).unwrap().dimensions(), (600, 800));
        assert_eq!(image::open(&out.backdrop).unwrap().dimensions(), (64, 64));
    }

    #[test]
    fn imports_an_image_as_600x800_webp_and_backdrop_64() {
        let tmp = tempdir().unwrap();
        let out = import_image(solid_image([20, 120, 80]), &tmp.path().join("covers/g1")).unwrap();
        assert_eq!(image::open(&out.cover).unwrap().dimensions(), (600, 800));
        assert_eq!(image::open(&out.backdrop).unwrap().dimensions(), (64, 64));
    }

    #[test]
    fn picks_red_accent_for_red_cover() {
        let hex = accent_from_image(&solid_image([200, 40, 40]));
        assert!(hex.starts_with('#'));
        let (red, green, blue) = rgb(&hex);
        assert!(red > 150, "{hex}");
        assert!(red > green.saturating_add(40), "{hex}");
        assert!(red > blue.saturating_add(40), "{hex}");
    }

    #[test]
    fn keeps_blue_accent_readable_on_dark() {
        let hex = accent_from_image(&solid_image([40, 40, 200]));
        let (red, green, blue) = rgb(&hex);
        assert!(contrast_ratio(red, green, blue) >= 4.5, "{hex}");
    }

    #[test]
    fn local_cover_prefers_cover_over_folder() {
        let tmp = tempdir().unwrap();
        solid_png(&tmp.path().join("folder.jpg"), 64, 64, [0, 100, 0]);
        solid_png(&tmp.path().join("cover.png"), 64, 64, [100, 0, 0]);
        let found = find_local_cover(tmp.path()).unwrap();
        assert_eq!(found.file_name().unwrap(), "cover.png");
    }

    #[test]
    fn folder_size_sums_files_recursively() {
        let tmp = tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("sub")).unwrap();
        fs::write(tmp.path().join("a.bin"), vec![0_u8; 100]).unwrap();
        fs::write(tmp.path().join("sub/b.bin"), vec![0_u8; 100]).unwrap();
        fs::write(tmp.path().join("sub/c.bin"), vec![0_u8; 100]).unwrap();
        assert_eq!(folder_size(tmp.path()), 300);
    }

    #[test]
    fn rejects_oversized_cover() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("huge.png");
        fs::write(&src, vec![0_u8; 21 * 1024 * 1024]).unwrap();
        let result = import_cover(&src, &tmp.path().join("out"));
        assert!(matches!(result, Err(ImageError::TooLarge)));
    }
}
