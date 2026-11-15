use antropic_launcher_lib::scan::{discover, rank, read_pe};
use std::fs;
use std::path::Path;
use tempfile::tempdir;

fn copy_test_exe(dest: &Path) {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::copy(std::env::current_exe().unwrap(), dest).unwrap();
}

#[test]
fn reads_steam_appid_from_txt() {
    let root = tempdir().unwrap();
    let game = root.path().join("Craft The World");
    fs::create_dir_all(&game).unwrap();
    copy_test_exe(&game.join("CraftWorld.exe"));
    fs::write(game.join("steam_appid.txt"), b" 248390\n").unwrap();

    let folders = discover(root.path()).unwrap();
    assert_eq!(folders[0].signals.steam_appid, Some(248390));
}

#[test]
fn discovers_games_with_cyrillic_paths_and_depth() {
    let root = tempdir().unwrap();
    let game = root.path().join("Стальная Тень");
    fs::create_dir_all(game.join("Binaries/Win64")).unwrap();
    copy_test_exe(&game.join("Binaries/Win64/SteelShade.exe"));
    copy_test_exe(&game.join("unins000.exe"));
    fs::write(game.join("bad.exe"), b"not a pe").unwrap();
    copy_test_exe(&game.join("deep/a/b/c/TooDeep.exe"));

    let ashen = root.path().join("Ashen Vale");
    copy_test_exe(&ashen.join("AshenVale.exe"));

    let folders = discover(root.path()).unwrap();
    assert_eq!(folders.len(), 2);

    let steel = folders
        .iter()
        .find(|folder| folder.game_dir.ends_with("Стальная Тень"))
        .unwrap();
    assert_eq!(steel.exes.len(), 2);

    let ranked = rank("Стальная Тень", &steel.exes);
    let chosen = ranked.chosen.unwrap();
    assert_eq!(chosen.depth, 2);
    assert_eq!(chosen.exe_path, game.join("Binaries/Win64/SteelShade.exe"));
    assert!(read_pe(&chosen.exe_path).is_some());
}
