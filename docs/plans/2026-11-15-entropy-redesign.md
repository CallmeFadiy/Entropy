# Entropy Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Переименовать лаунчер в Entropy, научить его отличать игры от служебных папок и переделать библиотеку в Terminal/Iris-список с установленными играми сверху.

**Architecture:** Классификатор живёт в `src-tauri/src/scan/classify.rs` и работает поверх `FolderCandidate`/`PeInfo`. Видимое имя и каталог данных меняются на Entropy с миграцией старого каталога. Фронтенд переходит с карточной сетки на сгруппированный терминальный список; избранное, недавнее и ручной скан удаляются.

**Tech Stack:** Tauri 2, Rust, rusqlite, React 19, TypeScript, Vitest, Playwright, NSIS.

**Spec:** `docs/specs/2026-11-15-entropy-redesign-design.md`

## Global Constraints

- Windows-only, offline; no network calls in the core.
- One root folder; direct subfolders only; exe search depth ≤ 3.
- Installed games first, white titles; missing games after, gray titles.
- No favorites, no recent section, no manual scan buttons.
- Visible name `Entropy`; internal Tauri identifier stays `com.antropic.launcher`.
- Data migrates from `%LOCALAPPDATA%\AntropicLauncher` to `%LOCALAPPDATA%\EntropyData`.
- Keep list/search fast; 500-folder full scan target ≤ 2 s.
- Use the existing Tauri/Rust/React patterns; no new UI framework.

## Review Focus

1. A folder containing only `setup.exe`, `unins000.exe` or `_CommonRedist` must not appear.
2. A real game with Unity/Unreal/Steam markers must appear even if the exe is small.
3. Existing games filtered out by a later classifier change must not be deleted from the DB.
4. Data migration must keep covers and statistics after the folder rename.
5. Auto-scan must not cause a double scan or close the window; failures stay non-fatal.
6. Installed/missing grouping must survive search and sorting.

---

### Task 1: Game classifier and folder signals

**Files:**
- Create: `src-tauri/src/scan/classify.rs`
- Modify: `src-tauri/src/scan/metadata.rs`
- Modify: `src-tauri/src/scan/discover.rs`
- Modify: `src-tauri/src/scan/mod.rs`
- Modify: `src-tauri/src/scan/service.rs`
- Test: inline `classify.rs` tests, `src-tauri/tests/scan_service.rs`, `src-tauri/tests/perf_scan.rs`

**Interfaces:**
- Consumes: `DiscoveredExe`, `PeInfo`, `FolderCandidate`.
- Produces:
```rust
pub struct FolderSignals {
    pub engine_marker: bool,
    pub steam_marker: bool,
    pub data_marker: bool,
}
pub struct Verdict {
    pub is_game: bool,
    pub score: i32,
}
pub fn classify(
    folder_name: &str,
    exes: &[DiscoveredExe],
    signals: &FolderSignals,
    pe: Option<&PeInfo>,
) -> Verdict;
```
- `PeInfo` gains `file_description: Option<String>`.

- [ ] **Step 1: Write failing classifier tests**

Add tests to `classify.rs`:
- `rejects_setup_only_folder`: `setup.exe`, no markers → `is_game == false`.
- `rejects_redist_folder`: folder `_CommonRedist`, a `dxsetup.exe` → false.
- `accepts_unity_game`: folder `Ashen Vale`, `AshenVale.exe` size 800_000, `UnityPlayer.dll` marker → true.
- `accepts_large_game_exe`: `Game.exe` 8_000_000, `PeInfo { product_name: Some("Ashen Vale"), .. }` → true.
- `rejects_small_tool_without_markers`: `tool.exe` 120_000, no markers, product `Tool` → false.
- `rejects_installer_product`: product `"Setup"`/file description `"Installer"` → false.

- [ ] **Step 2: Run tests and verify red**

Run: `cargo test -p antropic-launcher scan::classify`
Expected: FAIL because `classify` does not exist.

- [ ] **Step 3: Implement `FolderSignals` collection**

In `discover.rs`, add `signals: FolderSignals` to `FolderCandidate`. During the existing `WalkDir`:
- `UnityPlayer.dll`, `UE4Game.exe`, `UE5Game.exe` → `engine_marker`.
- `steam_api.dll`, `steam_api64.dll`, `steam_appid.txt`, `galaxy.dll`, `goggame.dll` → `steam_marker`.
- extensions `pak/assets/uasset/umap/bank/bundle/resS`, or depth-1 dirs `data/content/assets/binaries` → `data_marker`.
Do not read extra metadata for non-exe files.

- [ ] **Step 4: Implement `classify`**

Deny folder names: `_commonredist`, `directx`, `dotnet`, `vcredist`, `support`, `manual`, `docs`, `documentation`, `soundtrack`, `ost`, `mods`, `saves`, `savegames`, `config`, `tools`, `utilities`, `utils`, `editor`, `sdk`, `server`, `dedicatedserver`, `backup`, `cache`, `logs`, `screenshots`, `wallpapers`, `bonus`, `crack`, `update`, `patches`, `redist`, `installers`.
Deny exe names containing `setup`, `install`, `unins`, `redist`, `dxsetup`, `dotnet`, `crash`, `updater`, `helper`.
Deny PE product/description containing `installer`, `setup`, `uninstall`, `redistributable`, `driver`, `runtime`, `sdk`, `benchmark`, `dedicated server`, `editor`.
Score:
- engine/steam marker +4;
- data marker +2;
- ProductName +2, CompanyName +1, FileDescription +1;
- exe ≥ 5 MB +3, ≥ 1 MB +1;
- exe stem equals folder name (normalized) +1.
`is_game = score >= 4`.

- [ ] **Step 5: Wire into `run_scan`**

After `rank` and before cover import:
```rust
let pe = chosen.as_ref().and_then(|exe| read_pe(&exe.exe_path));
if !classify(&folder_name, &folder.exes, &folder.signals, pe.as_ref()).is_game {
    continue;
}
```
Keep `scanned`/`summary` unchanged; skipped folders never reach `apply_scan`.

- [ ] **Step 6: Update test fixtures**

In `src-tauri/tests/scan_service.rs` and `src-tauri/tests/perf_scan.rs`, add an empty `UnityPlayer.dll` next to each test exe, so the fixture is recognized as a game. Keep expected counts.

- [ ] **Step 7: Run tests and commit**

Run: `cargo test -p antropic-launcher`
Expected: PASS.
Commit: `feat: classify game folders before indexing`

---

### Task 2: Entropy name, data migration and icon

**Files:**
- Modify: `src-tauri/src/paths.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `crates/core/src/db.rs`
- Modify: `crates/tracker/src/main.rs`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `index.html`, `src/components/Sidebar.tsx`, `src/pages/OnboardingPage.tsx`, `src/pages/SettingsPage.tsx`, `README.md`
- Create: `assets/entropy-icon.svg`, `assets/entropy-icon.png`
- Replace: `src-tauri/icons/*`
- Test: `src-tauri/src/paths.rs` unit tests, `crates/core/tests/db.rs`

**Interfaces:**
- Produces:
```rust
pub struct DataDir { pub path: PathBuf, pub migrated_from: Option<PathBuf> }
pub fn ensure_data_dir() -> std::io::Result<DataDir>;
pub fn data_dir() -> PathBuf;          // ...\EntropyData
pub fn legacy_data_dir() -> PathBuf;   // ...\AntropicLauncher
pub(crate) fn migrate_dir(old: &Path, new: &Path) -> std::io::Result<bool>;
pub fn rewrite_cover_prefix(conn: &Connection, old: &Path, new: &Path) -> Result<(), DbError>;
```

- [ ] **Step 1: Write failing migration tests**

In `paths.rs`:
- create `old` with `library.db`, call `migrate_dir(&old, &new)`, assert new file exists, old gone, return `true`.
- call again, assert `false` and new untouched.
In `crates/core/tests/db.rs`:
- insert game with `cover_path` under old prefix, call `rewrite_cover_prefix`, assert new prefix.

- [ ] **Step 2: Implement migration**

`ensure_data_dir`:
1. `new = LOCALAPPDATA/EntropyData`; `old = LOCALAPPDATA/AntropicLauncher`.
2. If `new` absent and `old` exists, `migrate_dir`.
3. `create_dir_all(new)`.
4. Return `DataDir { path, migrated_from: Some(old) if migrated else None }`.
If rename fails, log and fall back to old path (`DataDir { old, None }`) so data is not lost.

- [ ] **Step 3: Wire into startup and tracker**

- `lib.rs` uses `data_dir.path`; if `migrated_from` is `Some`, call `rewrite_cover_prefix` after `db::migrate`.
- `tracker/src/main.rs` logs to `LOCALAPPDATA/Entropy/logs`.
- Settings data path now shows `EntropyData`.

- [ ] **Step 4: Rename visible product**

- `tauri.conf.json`: `productName: "Entropy"`, window title `Entropy`, descriptions mention Entropy.
- `index.html` title, sidebar brand `ENTROPY / LOCAL LIBRARY`, onboarding title, settings About.
- README product name.
- Keep Tauri identifier and binary names.

- [ ] **Step 5: Create pixel-dissolve icon**

Create `assets/entropy-icon.svg`: 1024×1024 dark rounded square, pixel `E` blocks with Iris gradient (`#a78bfa → #f472b6 → #60a5fa`), a few detached blocks. Render to `assets/entropy-icon.png`; run `npx tauri icon assets/entropy-icon.png`; restore only the Windows icon files if mobile folders are generated.

- [ ] **Step 6: Run tests and commit**

Run: `cargo test -p antropic-core`, `cargo test -p antropic-launcher --test launch`, `npm run typecheck`.
Commit: `feat: rename to Entropy and migrate app data`

---

### Task 3: Remove favorites, recent and manual scan; auto-scan

**Files:**
- Modify: `src-tauri/src/library.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`
- Modify: `src/api/types.ts`, `src/api/client.ts`, `src/api/mock.ts`
- Modify: `src/App.tsx`, `src/hooks/useLibrary.ts`, `src/hooks/useScanStatus.ts`
- Modify: `src/components/Sidebar.tsx`, `src/components/Topbar.tsx`, `src/components/GameCard.tsx`, `src/pages/LibraryPage.tsx`, `src/pages/GamePage.tsx`, `src/pages/SettingsPage.tsx`, `src/pages/OnboardingPage.tsx`
- Test: `src/pages/LibraryPage.test.tsx`, `src/pages/GamePage.test.tsx`, `src/pages/SettingsPage.test.tsx`, `src/App.test.tsx`

**Interfaces:**
- Produces: `groupGames(games, sort) -> { installed: GameCard[]; missing: GameCard[] }` in `src/lib/library.ts`.
- Removes: `toggleFavorite`, `favorite` DTO fields, `cancel_scan` command/client, scan/cancel buttons.

- [ ] **Step 1: Write failing frontend tests**

- `LibraryPage` renders installed group before missing; installed title has class/status `installed`, missing title has `missing`.
- No `Избранное` nav or button.
- No `Сканировать` button in `Topbar`/`SettingsPage`.
- `App` calls `api.scanLibrary` once on startup when root exists.
- `GamePage` has no favorite button.

- [ ] **Step 2: Remove favorites**

- Remove `favorite` from `GameCardDto`, `GameDto`, `list_games`, `to_game_dto`, `toggle_favorite` from `library.rs`.
- Remove `toggle_favorite` command + handler registration.
- Remove `toggleFavorite` from client/mock/types.
- Remove star from `GameCard`/`GamePage`; remove `.game-card__favorite` CSS.
- Keep SQLite column and `Game.favorite` model field.

- [ ] **Step 3: Remove recent and filters**

- Sidebar items: `Библиотека`, `Статистика`, `Настройки` only.
- Library: search + sort only; no segmented filters.
- Remove `Filter` / `filterGames` favorites branch; add `groupGames`.
- Sort within each group using existing `sortGames`.

- [ ] **Step 4: Remove manual scan and add auto-scan**

- `Topbar`: no scan/cancel buttons; show `ИНДЕКСИРУЮ…` and progress only when running.
- `SettingsPage`: no scan button; `pickRoot` saves and calls `api.scanLibrary`.
- `App.tsx`: after settings load and `uiReady`, if `rootPath`, call `api.scanLibrary().catch(...)` once. Do not block rendering.
- `useScanStatus`: keep `{running, progress}`; remove scan/cancel/error if unused.
- Remove `cancel_scan` command/client if no UI references remain.

- [ ] **Step 5: Group list**

- `LibraryPage` renders `Установлены` group first (`status !== "missing"`), then `Не найдены` (`status === "missing"`), each with count.
- Installed title white; missing title `--missing-text`.
- Missing rows/thumbnails grayscale/dashed; no play affordance.
- Search filters both groups; sort applies inside groups.

- [ ] **Step 6: Run tests and commit**

Run: `npm test`, `npm run typecheck`, `cargo test -p antropic-launcher`.
Commit: `feat: add automatic scans and installed-first library`

---

### Task 4: Terminal/Iris visual redesign

**Files:**
- Modify: `src/styles/tokens.css`, `src/styles/app.css`
- Replace: `src/components/GameCard.tsx` with `src/components/GameRow.tsx`
- Modify: `src/components/Sidebar.tsx`, `Topbar.tsx`, `AppShell.tsx`
- Modify: `src/pages/LibraryPage.tsx`, `GamePage.tsx`, `OnboardingPage.tsx`, `SettingsPage.tsx`, `StatsPage.tsx`
- Modify: `src/pages/*.test.tsx`, `src/App.test.tsx`
- Create: `docs/verification/entropy-library.png`, `entropy-game.png`, `entropy-onboarding.png`

**Visual contract (from `docs/mockups/entropy-terminal-palettes.html`, Iris):**
- Background `#080711`, panel `#0e0b1a`, text `#f3edff`, muted `#8b7fa8`, line `rgba(180,150,255,.15)`.
- Accent `#a78bfa`, secondary `#f472b6`, tertiary `#60a5fa`.
- Mesh background: radial violet/pink/blue over `#080711`; gradient text/buttons.
- Mono labels: `Cascadia Mono`, `Consolas`, monospace.
- Sidebar `01/02/03`, brand `ENTROPY`; no recent/favorites.
- Library rows: thumbnail, name, meta, `ON DISK`/`MISSING`, arrow.
- Installed names `--text`; missing names `--missing`.
- Remove card-grid CSS and favorite star.

- [ ] **Step 1: Replace tokens and base shell**

Update tokens and `.app/.sidebar/.topbar/.content` to Iris terminal; add mesh `::before`; keep focus-visible and reduced-motion.

- [ ] **Step 2: Build `GameRow` and library list**

`GameRow` props: `{ game, onOpen }`; no favorite. Render thumbnail, title, duration/date, status tag, arrow. Library groups with `// УСТАНОВЛЕНЫ` and `// НЕ НАЙДЕНЫ`; empty state terminal-styled.

- [ ] **Step 3: Restyle game page**

Terminal hero: cover left, title, meta, `PLAY` gradient button, stats panels, install details, sessions table. Remove favorite button. Keep edit/relink/delete.

- [ ] **Step 4: Restyle onboarding, settings, stats**

Onboarding: terminal brand, folder card, no offline/account/sqlite footer. Settings: terminal panels, no scan button, Entropy About. Stats: terminal summary/top/recent table.

- [ ] **Step 5: Screenshot and inspect**

Run mock: `npm run dev:mock`, then Playwright screenshots of library, game, onboarding, settings. Compare with the Iris mockup; fix hierarchy/contrast. Check 1280×800 and 980×640.

- [ ] **Step 6: Run tests and commit**

Run: `npm test`, `npm run typecheck`.
Commit: `feat: apply Entropy Terminal Iris redesign`

---

### Task 5: Build, install and verify

**Files:**
- Modify: `docs/verification.md`, `docs/verification/installer.md`, `README.md`
- Replace: `docs/verification/*.png`
- Build: `target/release/bundle/nsis/Entropy_0.1.0_x64-setup.exe`

- [ ] **Step 1: Full verification**

Run: `scripts/verify.ps1` (update clippy/test names if needed).
Expected: all tests, clippy, frontend, perf pass.

- [ ] **Step 2: Build installer**

Run: `npm run tauri build`.
Expected: `Entropy_0.1.0_x64-setup.exe`; record size/SHA-256.

- [ ] **Step 3: Smoke with mixed folder**

Create a temp library containing:
- `Ashen Vale` with `AshenVale.exe`, `UnityPlayer.dll`, `cover.png`;
- `Setup` with `setup.exe`;
- `_CommonRedist` with `dxsetup.exe`;
- `Tool` with a small non-game exe.
Set root, auto-scan, assert only `Ashen Vale` appears. Verify installed group/white, missing group/gray after moving the game folder out and rescanning.

- [ ] **Step 4: Install and check Entropy**

Install per-user; verify Start Menu/installer name `Entropy`, icon, data migration from `AntropicLauncher`, launch/auto-return, cover, settings.
Uninstall and confirm `%LOCALAPPDATA%\EntropyData` remains.

- [ ] **Step 5: Update docs and commit**

Record hash/size, test counts, screenshots, classifier limitations.
Commit: `build: ship Entropy 0.1.0`
