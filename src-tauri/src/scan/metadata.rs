use std::ffi::OsStr;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeInfo {
    pub product_name: Option<String>,
    pub company_name: Option<String>,
    pub file_description: Option<String>,
    pub version: Option<String>,
}

pub fn is_pe_file(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut header = [0_u8; 64];
    if file.read_exact(&mut header).is_err() || &header[0..2] != b"MZ" {
        return false;
    }
    let offset = u32::from_le_bytes(header[0x3c..0x40].try_into().unwrap()) as u64;
    if file.seek(SeekFrom::Start(offset)).is_err() {
        return false;
    }
    let mut signature = [0_u8; 4];
    file.read_exact(&mut signature).is_ok() && &signature == b"PE\0\0"
}

pub fn read_pe(path: &Path) -> Option<PeInfo> {
    if !is_pe_file(path) {
        return None;
    }

    let mut info = PeInfo::default();
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let size = unsafe { GetFileVersionInfoSizeW(wide.as_ptr(), std::ptr::null_mut()) };
    if size == 0 {
        return Some(info);
    }

    let mut buffer = vec![0_u8; size as usize];
    let ok = unsafe {
        GetFileVersionInfoW(
            wide.as_ptr(),
            0,
            size,
            buffer.as_mut_ptr() as *mut core::ffi::c_void,
        )
    };
    if ok == 0 {
        return Some(info);
    }

    if let Some((version, translation)) = read_fixed(&buffer) {
        info.version = version;
        let (lang, codepage) = translation.unwrap_or((0x0409, 0x04b0));
        info.product_name = query_string(&buffer, lang, codepage, "ProductName");
        info.company_name = query_string(&buffer, lang, codepage, "CompanyName");
        info.file_description = query_string(&buffer, lang, codepage, "FileDescription");
    }

    Some(info)
}

type FixedInfo = Option<(Option<String>, Option<(u16, u16)>)>;

fn read_fixed(buffer: &[u8]) -> FixedInfo {
    let mut pointer = std::ptr::null_mut();
    let mut length = 0_u32;
    let subblock = wide_str("\\");
    let ok = unsafe {
        VerQueryValueW(
            buffer.as_ptr() as *const core::ffi::c_void,
            subblock.as_ptr(),
            &mut pointer,
            &mut length,
        )
    };
    if ok == 0 || pointer.is_null() || length < 16 {
        return None;
    }

    let bytes = unsafe { std::slice::from_raw_parts(pointer as *const u8, length as usize) };
    let signature = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    if signature != 0xFEEF_04BD {
        return None;
    }
    let ms = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
    let ls = u32::from_le_bytes(bytes[12..16].try_into().ok()?);
    let version = format!("{}.{}.{}.{}", ms >> 16, ms & 0xffff, ls >> 16, ls & 0xffff);

    let mut translation_pointer = std::ptr::null_mut();
    let mut translation_length = 0_u32;
    let translations = wide_str("\\VarFileInfo\\Translation");
    let ok = unsafe {
        VerQueryValueW(
            buffer.as_ptr() as *const core::ffi::c_void,
            translations.as_ptr(),
            &mut translation_pointer,
            &mut translation_length,
        )
    };
    let translation = if ok != 0 && !translation_pointer.is_null() && translation_length >= 4 {
        let bytes = unsafe {
            std::slice::from_raw_parts(
                translation_pointer as *const u8,
                translation_length as usize,
            )
        };
        Some((
            u16::from_le_bytes(bytes[0..2].try_into().ok()?),
            u16::from_le_bytes(bytes[2..4].try_into().ok()?),
        ))
    } else {
        None
    };

    Some((Some(version), translation))
}

fn query_string(buffer: &[u8], lang: u16, codepage: u16, key: &str) -> Option<String> {
    let subblock = wide_str(&format!(
        "\\StringFileInfo\\{lang:04X}{codepage:04X}\\{key}"
    ));
    let mut pointer = std::ptr::null_mut();
    let mut length = 0_u32;
    let ok = unsafe {
        VerQueryValueW(
            buffer.as_ptr() as *const core::ffi::c_void,
            subblock.as_ptr(),
            &mut pointer,
            &mut length,
        )
    };
    if ok == 0 || pointer.is_null() || length == 0 {
        return None;
    }

    let words = unsafe { std::slice::from_raw_parts(pointer as *const u16, length as usize) };
    let end = words
        .iter()
        .position(|word| *word == 0)
        .unwrap_or(words.len());
    let value = String::from_utf16_lossy(&words[..end]);
    let value = value.trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn wide_str(value: &str) -> Vec<u16> {
    OsStr::new(value).encode_wide().chain(Some(0)).collect()
}

pub fn clean_title(folder: &str) -> String {
    let mut without_brackets = String::new();
    let mut depth = 0_u32;
    for ch in folder.chars() {
        match ch {
            '[' | '(' => depth += 1,
            ']' | ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => without_brackets.push(ch),
            _ => {}
        }
    }

    let mut words = Vec::new();
    let normalized = without_brackets.replace('_', " ");
    for word in normalized.split_whitespace() {
        let lower = word.to_lowercase();
        let version = lower
            .strip_prefix('v')
            .map(|rest| {
                !rest.is_empty()
                    && rest
                        .chars()
                        .all(|ch| ch.is_ascii_digit() || ch == '.' || ch == '-')
            })
            .unwrap_or(false);
        if version || matches!(lower.as_str(), "repack" | "rip" | "portable") {
            continue;
        }
        words.push(word);
    }

    let cleaned = words
        .join(" ")
        .trim_matches(|ch: char| ch == '-' || ch == '_' || ch.is_whitespace())
        .to_string();
    if cleaned.is_empty() {
        folder.trim().to_string()
    } else {
        cleaned
    }
}

pub fn default_working_dir(exe: &Path) -> PathBuf {
    exe.parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_repack_suffixes() {
        assert_eq!(clean_title("Ashen Vale [Repack] v1.2 (2024)"), "Ashen Vale");
    }

    #[test]
    fn clean_title_keeps_cyrillic() {
        assert_eq!(clean_title("Стальная Тень v2.0"), "Стальная Тень");
    }

    #[test]
    fn default_cwd_is_exe_parent() {
        assert_eq!(
            default_working_dir(Path::new(r"D:\Games\Game\Binaries\Win64\Game.exe")),
            PathBuf::from(r"D:\Games\Game\Binaries\Win64")
        );
    }

    #[test]
    fn reads_pe_from_the_test_binary() {
        let path = std::env::current_exe().unwrap();
        assert!(is_pe_file(&path));
        assert!(read_pe(&path).is_some());
    }
}
