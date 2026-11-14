use sha2::{Digest, Sha256};

pub fn normalize(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn strong(exe_name: &str, exe_size: u64, product_name: &str) -> String {
    hash(&format!(
        "{}|{}|{}",
        normalize(exe_name),
        exe_size,
        normalize(product_name)
    ))
}

pub fn weak(exe_name: &str, product_name: &str, folder_name: &str) -> String {
    hash(&format!(
        "{}|{}|{}",
        normalize(exe_name),
        normalize(product_name),
        normalize(folder_name)
    ))
}

fn hash(input: &str) -> String {
    format!("{:x}", Sha256::digest(input.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_is_case_insensitive() {
        assert_eq!(
            strong("Game.EXE", 100, "Game"),
            strong("game.exe", 100, "game")
        );
    }

    #[test]
    fn strong_changes_with_size() {
        assert_ne!(
            strong("game.exe", 100, "Game"),
            strong("game.exe", 101, "Game")
        );
    }

    #[test]
    fn weak_uses_folder_name() {
        assert_ne!(
            weak("game.exe", "Game", "Ashen Vale"),
            weak("game.exe", "Game", "Ashen Vale Copy")
        );
    }

    #[test]
    fn normalize_collapses_spaces() {
        assert_eq!(normalize("  Ashen   Vale "), "ashen vale");
    }
}
