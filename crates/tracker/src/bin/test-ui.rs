use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut game_id = String::new();
    let mut error = String::new();

    let mut i = 1;
    while i < args.len() {
        if args[i] == "--game-id" && i + 1 < args.len() {
            game_id = args[i + 1].clone();
            i += 1;
        } else if let Some(value) = args[i].strip_prefix("--error=") {
            error = value.to_string();
        }
        i += 1;
    }

    if let Ok(marker) = std::env::var("TEST_UI_MARKER") {
        let _ = fs::write(marker, format!("{game_id}|{error}"));
    }
}
