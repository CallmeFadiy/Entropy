# Antropic Launcher Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use subagent-driven-development (recommended) or executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Собрать Windows-лаунчер над одной локальной папкой с играми: автоскан, единая страница игры, точный учёт сессий через отдельный трекер и сохранение статистики после исчезновения папки.

**Architecture:** Tauri 2 UI на React/TypeScript, Rust-бэкенд и SQLite WAL. Отдельный `antropic-tracker.exe` запускает игру в Job Object, пишет сессию и возвращает лаунчер после выхода. Один шаблон страницы, тема из обложки, офлайн-ядро.

**Tech Stack:** Tauri 2, React 19, TypeScript, Vite, Rust 1.99 MSVC, `rusqlite` (bundled SQLite), Windows Job Objects, Vitest + React Testing Library, Playwright (Python) для скриншотов, NSIS.

**Spec:** `docs/specs/2026-11-15-antropic-launcher-design.md`

## Global Constraints

- Только Windows 10 22H2+ / Windows 11 x64. Без прав администратора.
- Ядро работает офлайн: ни одного сетевого запроса в рантайме, без удалённых шрифтов и картинок.
- Данные приложения: `%LOCALAPPDATA%\AntropicLauncher` (`library.db`, `covers`, `logs`, `backups`, `requests`, `pending`).
- Одна корневая папка; прямые подпапки — игры; exe ищется на глубине до 3.
- Один шаблон страницы игры. Никакого HTML из папки игры.
- В MVP нет магазина, загрузок, аккаунтов, трея, автообновления и ручного добавления игр.
- Лаунчер не изменяет и не удаляет файлы игр. Пропавшие игры не удаляются из библиотеки автоматически.
- Ручные поля игры и установки защищены от скана.
- SQLite: WAL, `foreign_keys=ON`, `busy_timeout=5000`; время в UTC RFC3339.
- Интерфейс русский, тёмная тема.
- Цели: установщик ≤ 20 МБ, холодный старт ≤ 1,5 с, трекер ≤ 10 МБ и 0,0% CPU, скан 500 папок ≤ 2 с. Всё измеряется, не обещается.
- Один git-коммит на задачу. Репозиторий инициализируется в Task 1; удалённого репозитория нет.

## Review Focus

Пять случаев, которые спецификация подразумевает, но обычные тесты не поймают. Для каждого тест добавлен в задачу, владеющую кодом.

1. **Трекер убит во время игры** — игра должна продолжить работу, а сессия при следующем старте стать `interrupted` по heartbeat. Тест: Task 14.
2. **Диск с корнем отключён во время скана** — ни одна игра не должна стать `missing`. Тест: Task 6 и Task 14.
3. **Папка перенесена vs появилась вторая копия** — статистика не должна прилипнуть к чужой копии. Тест: Task 6.
4. **Трекер не стартовал (антивирус, отсутствует sidecar)** — окно не должно закрыться молча. Тест: Task 3 и Task 13.
5. **Кириллица, пробелы и длинные пути** — скан, запрос запуска и старт игры должны работать. Тесты: Task 3, Task 4, Task 14.

## File Structure

```
.
├─ .gitignore
├─ package.json
├─ package-lock.json
├─ tsconfig.json
├─ vite.config.ts
├─ index.html
├─ Cargo.toml                         # workspace
├─ crates/
│  ├─ core/                           # модели, БД, отпечатки, мьютекс UI
│  │  ├─ Cargo.toml
│  │  ├─ src/{lib,models,db,fingerprint,time,instance}.rs
│  │  └─ tests/db.rs
│  └─ tracker/                        # отдельный бинарник и тестовые фикстуры
│     ├─ Cargo.toml
│     ├─ src/{main,request,job,session,ui}.rs
│     ├─ src/bin/{test-game,test-ui}.rs
│     └─ tests/tracker.rs
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ build.rs
│  ├─ tauri.conf.json
│  ├─ capabilities/default.json
│  ├─ binaries/                       # сюда кладётся собранный трекер
│  └─ src/
│     ├─ {main,lib,state,error,paths,instance,dto,launch,images,library,stats,settings,commands}.rs
│     ├─ scan/{mod,discover,rank,metadata,apply,service}.rs
│     └─ tests/                       # интеграционные тесты бэкенда
├─ src/
│  ├─ {main,App,router}.tsx
│  ├─ api/{client,types,mock}.ts
│  ├─ components/{AppShell,Sidebar,Topbar,GameCard,Cover,Button,Dialog,Toast,EmptyState}.tsx
│  ├─ pages/{Onboarding,Library,Game,Stats,Settings}Page.tsx
│  ├─ hooks/{useLibrary,useGame,useLaunch,useToasts}.tsx
│  ├─ lib/{format,library,initials,theme}.ts
│  ├─ styles/{tokens,app}.css
│  └─ i18n/ru.ts
├─ tests/ui/shot.py                   # Playwright-скриншоты
├─ scripts/{build-tracker.ps1,verify.ps1}
├─ docs/{specs,mockups,plans,verification}/
└─ README.md
```

---

## Task 1: Workspace, core models, SQLite schema, fingerprints

**Files:**
- Create: `.gitignore`, `Cargo.toml`, `rust-toolchain.toml`
- Create: `crates/core/Cargo.toml`, `crates/core/src/{lib,models,db,fingerprint,time}.rs`
- Test: `crates/core/tests/db.rs`, unit tests in `fingerprint.rs`

**Interfaces:**
- Consumes: nothing.
- Produces: `antropic_core::{models,db,fingerprint,time}` with types `Game`, `Installation`, `LaunchCandidate`, `InstallationStatus`, `Session`, `SessionStatus`, `GameStats`, `GameWithStats`, `ReconcileReport`; functions listed below.

- [ ] **Step 1: Write failing migration test**

```rust
// crates/core/tests/db.rs
use antropic_core::db::*;
use antropic_core::models::*;

#[test]
fn migrate_creates_schema_and_view() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 1);
    let view: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='view' AND name='game_stats'",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(view, 1);
}
```

- [ ] **Step 2: Run it and verify it fails**

Run: `cargo test -p antropic-core migrate_creates_schema_and_view`  
Expected: FAIL — crate/module does not exist.

- [ ] **Step 3: Implement models, schema and migration**

Create the workspace and core crate. The migration is the SQL from the spec §6, plus `CREATE VIEW game_stats`. Include these signatures:

```rust
pub fn open(path: &Path) -> Result<Connection, DbError>;
pub fn open_in_memory() -> Result<Connection, DbError>;
pub fn migrate(conn: &mut Connection) -> Result<(), DbError>;
pub fn insert_game(conn: &Connection, game: &Game) -> Result<(), DbError>;
pub fn get_game(conn: &Connection, id: &str) -> Result<Option<Game>, DbError>;
pub fn insert_installation(conn: &Connection, inst: &Installation) -> Result<(), DbError>;
pub fn installation_for_game(conn: &Connection, game_id: &str) -> Result<Option<Installation>, DbError>;
pub fn insert_session(conn: &Connection, s: &Session) -> Result<(), DbError>;
pub fn insert_session_if_missing(conn: &Connection, s: &Session) -> Result<(), DbError>;
pub fn get_session(conn: &Connection, id: &str) -> Result<Option<Session>, DbError>;
pub fn update_session_running(conn: &Connection, id: &str, pid: u32, started_at: DateTime<Utc>) -> Result<(), DbError>;
pub fn heartbeat(conn: &Connection, id: &str, now: DateTime<Utc>, duration_sec: i64) -> Result<(), DbError>;
pub fn finish_session(conn: &Connection, id: &str, ended_at: DateTime<Utc>, duration_sec: i64, exit_code: Option<i32>, status: SessionStatus, error: Option<&str>) -> Result<(), DbError>;
pub fn sessions_for_game(conn: &Connection, game_id: &str, limit: usize) -> Result<Vec<Session>, DbError>;
pub fn stats_for_game(conn: &Connection, game_id: &str) -> Result<GameStats, DbError>;
pub fn reconcile_sessions(conn: &Connection, now: DateTime<Utc>) -> Result<ReconcileReport, DbError>;
```

Use `uuid::Uuid::new_v4()`, `chrono::DateTime<Utc>`, and `to_db`/`from_db` with `to_rfc3339_opts(SecondsFormat::Secs, true)`.

- [ ] **Step 4: Run migration test to verify it passes**

Run: `cargo test -p antropic-core migrate_creates_schema_and_view`  
Expected: PASS.

- [ ] **Step 5: Add failing session/stats and reconcile tests**

```rust
#[test]
fn stats_count_only_finished_sessions() {
    // insert game + 3600s Ended + 60s Failed
    // assert total_sec == 3600, session_count == 1
}

#[test]
fn reconcile_closes_stale_sessions() {
    // starting 3 minutes old -> Failed
    // running with heartbeat 10 minutes old -> Interrupted, duration = heartbeat - start
    // running with fresh heartbeat -> untouched
}
```

- [ ] **Step 6: Implement session functions and reconcile; run tests**

Run: `cargo test -p antropic-core`  
Expected: PASS.

- [ ] **Step 7: Add fingerprint tests and implementation**

```rust
assert_eq!(strong("Game.EXE", 100, "Game"), strong("game.exe", 100, "game"));
assert_ne!(strong("game.exe", 100, "Game"), strong("game.exe", 101, "Game"));
assert_eq!(normalize("  Ashen   Vale "), "ashen vale");
```

`strong` and `weak` return lowercase hex SHA-256. Add `sha2`.

- [ ] **Step 8: Initialize git and commit**

```bash
git init
git add .gitignore Cargo.toml rust-toolchain.toml crates/core
git commit -m "feat: add core models, sqlite schema and fingerprints"
```

---

## Task 2: Tracker process, Job Object, session journal and auto-return

**Files:**
- Create: `crates/tracker/Cargo.toml`
- Create: `crates/tracker/src/{main,request,job,session,ui}.rs`
- Create: `crates/tracker/src/bin/{test-game,test-ui}.rs` (behind feature `test-fixtures`)
- Create: `crates/core/src/launch.rs`, `crates/core/src/instance.rs`
- Test: `crates/tracker/tests/tracker.rs`
- Modify: `Cargo.toml` workspace members

**Interfaces:**
- Consumes: `core::db::{open,insert_session_if_missing,update_session_running,heartbeat,finish_session,get_session}`, `core::models::SessionStatus`.
- Produces: `core::launch::LaunchRequest`; `antropic-tracker.exe --request <path> [--heartbeat-ms N]`; `core::instance::{create_ui_mutex, ui_running}`; `core::db::import_pending(conn, dir)`.

- [ ] **Step 1: Write failing end-to-end tracker test**

```rust
use antropic_core::launch::LaunchRequest;

#[test]
fn runs_game_and_records_session() {
    let tmp = tempfile::tempdir().unwrap();
    let mut conn = core::db::open(&tmp.path().join("library.db")).unwrap();
    core::db::migrate(&mut conn).unwrap();
    // insert game/installation/session starting
    let request = LaunchRequest {
        db: tmp.path().join("library.db"),
        session_id: "s1".into(),
        game_id: "g1".into(),
        installation_id: "i1".into(),
        exe: PathBuf::from(env!("CARGO_BIN_EXE_test-game")),
        cwd: tmp.path().to_path_buf(),
        args: "--sleep-ms 600".into(),
        return_ui: false,
        ui_exe: PathBuf::new(),
    };
    let path = write_request(&tmp, &request);
    let status = Command::new(env!("CARGO_BIN_EXE_antropic-tracker"))
        .args(["--request", path.to_str().unwrap(), "--heartbeat-ms", "100"])
        .status().unwrap();
    assert!(status.success());
    let s = core::db::get_session(&conn, "s1").unwrap().unwrap();
    assert_eq!(s.status, SessionStatus::Ended);
    assert!(s.duration_sec >= 0 && s.duration_sec <= 5);
}
```

- [ ] **Step 2: Run it and verify it fails**

Run: `cargo test -p antropic-tracker --features test-fixtures runs_game_and_records_session`  
Expected: FAIL — crate/binaries do not exist.

- [ ] **Step 3: Implement request parsing, test game and basic launch**

`test-game` accepts `--sleep-ms N`, `--spawn-child-sleep-ms N`, `--exit-code N`, `--abort`. `LaunchRequest` fields exactly as in spec §5. Tracker parses `--request`, reads the file, deletes it, opens DB, inserts session if missing, creates a Job Object with `JOBOBJECT_ASSOCIATE_COMPLETION_PORT`, creates the process suspended with `CreateProcessW`, assigns the job, resumes, updates `running`, waits for `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`, writes `ended`, exits.

- [ ] **Step 4: Run basic test to verify it passes**

Run: `cargo test -p antropic-tracker --features test-fixtures runs_game_and_records_session`  
Expected: PASS.

- [ ] **Step 5: Add failing tests for child processes, crash, auto-return and journal**

```rust
#[test] fn tracks_child_after_parent_exits() {
    // test-game --spawn-child-sleep-ms 700 exits immediately; duration >= 5
}
#[test] fn records_abnormal_exit_as_crashed() {
    // test-game --abort; assert SessionStatus::Crashed
}
#[test] fn spawns_ui_unless_mutex_exists() {
    // ui_exe = test-ui; TEST_UI_MARKER path; assert marker after exit
    // then hold core::instance::create_ui_mutex() and assert no marker
}
#[test] fn writes_pending_journal_when_db_is_locked() {
    // BEGIN EXCLUSIVE on DB, run tracker, assert pending/session-*.json
    // rollback, import_pending, assert session ended
}
```

- [ ] **Step 6: Implement child tracking, crash status, UI spawn and journal; run tests**

For the journal: tracker first writes `pending/session-<id>.json` atomically (temp + rename), then updates SQLite; if the DB write fails, the file stays. `import_pending` reads and applies files, then removes them. `ui_running()` opens `Local\AntropicLauncher.UiMutex` with `SYNCHRONIZE`; the tracker spawns `ui_exe --game-id <id>` (and `--error=launch` when the launch failed) only if the mutex is absent and `return_ui` is true. Tracker logs to `%LOCALAPPDATA%\AntropicLauncher\logs\tracker-YYYY-MM-DD.log` with daily rotation and 7 days retention.

Run: `cargo test -p antropic-tracker --features test-fixtures`  
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml crates/core crates/tracker
git commit -m "feat: add job-object tracker with session journal and auto-return"
```

---

## Task 3: Tauri shell, launch service and startup handshake

**Files:**
- Create: `src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json}`
- Create: `src-tauri/src/{main,lib,state,error,paths,launch,commands}.rs`
- Create: `index.html`, `src/main.tsx`, minimal `package.json`, `vite.config.ts`
- Create: `scripts/build-tracker.ps1`
- Test: `src-tauri/src/launch.rs` unit tests

**Interfaces:**
- Consumes: `core::db::*`, `core::launch::LaunchRequest`, `core::instance::create_ui_mutex`.
- Produces: Tauri command `launch_game(game_id) -> LaunchResultDto`; `ui_ready`; `LaunchResult { status, session_id, error }`; `resolve_tracker_path`; `parse_initial_route`; named UI mutex created in `setup`.

```rust
pub fn build_request(db: &Path, session_id: &str, game_id: &str, installation: &Installation, ui_exe: &Path, return_ui: bool) -> LaunchRequest;
pub fn wait_for_start(db: &Path, session_id: &str, timeout: Duration) -> Result<StartOutcome, LaunchError>;
pub enum StartOutcome { Running, Failed(String), Timeout }
pub fn resolve_tracker_path(env_override: Option<PathBuf>, current_exe: &Path, manifest_dir: &Path) -> PathBuf;
pub fn parse_initial_route(args: &[String]) -> InitialRoute;
pub enum LaunchError { TrackerMissing, Spawn(String), Db(String), InvalidState(String) }
pub struct LaunchResultDto { pub status: String, pub session_id: String, pub error: Option<String> }
pub struct InitialRoute { pub game_id: Option<String>, pub error: Option<String> }
```


- [ ] **Step 1: Write failing launch-service tests**

```rust
#[test]
fn waits_until_session_becomes_running() {
    // spawn a thread that sets status Running after 50ms
    // wait_for_start(db, "s1", 500ms) -> StartOutcome::Running
}
#[test]
fn returns_failed_and_timeout() { /* Failed status; 200ms timeout */ }
#[test]
fn preserves_cyrillic_and_spaces_in_request() {
    let inst = installation_fixture(r"D:\Игры\Стальная Тень", "SteelShade.exe", "--windowed");
    let r = build_request(Path::new("library.db"), "s1", "g1", &inst, Path::new("ui.exe"), true);
    assert!(r.exe.to_string_lossy().contains("Стальная Тень"));
    assert_eq!(r.args, "--windowed");
}
#[test]
fn parses_initial_route_flags() {
    assert_eq!(parse_initial_route(&["--game-id".into(), "g1".into()]).game_id.as_deref(), Some("g1"));
    assert_eq!(parse_initial_route(&["--error=launch".into()]).error.as_deref(), Some("launch"));
}
```


- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher`  
Expected: FAIL — crate/module missing.

- [ ] **Step 3: Implement Tauri shell and launch service**

Create the UI mutex in `setup`. Register `tauri-plugin-dialog`, `tauri-plugin-opener` and `tauri-plugin-window-state`. Initialize `tracing` to `logs/launcher-YYYY-MM-DD.log` with daily rotation and 7 days retention. Store `started_at: Instant` in `AppState` and add a `ui_ready` command that logs `cold_start_ms` once, so Task 14 can measure startup without a stopwatch. `build_request` writes paths as `PathBuf`; `wait_for_start` opens the DB read-only, polls every 100 ms for up to 3 s, returns `Running`, `Failed(String)` or `Timeout`. `launch_game`:

1. Load game + installation; reject `missing`/`needs_choice`.
2. Insert session `starting`.
3. Write `requests/launch-<id>.json` atomically.
4. Resolve tracker path: `ANTROPIC_TRACKER` env, then next to `current_exe()`, then `target/debug/antropic-tracker.exe`.
5. Spawn tracker without console.
6. `wait_for_start`; if timeout, mark `failed` only if still `starting`.
7. Return `LaunchResultDto`.

`parse_initial_route` accepts `--game-id <id>` and `--error=launch`. Register a single-instance plugin later in Task 13, not here.

- [ ] **Step 4: Run tests and smoke-test the shell**

Run: `cargo test -p antropic-launcher`  
Expected: PASS.  
Run: `npm install`, `scripts/build-tracker.ps1`, then `npm run tauri dev`  
Expected: окно открывается, трекер собран, команда `launch_game` доступна.

- [ ] **Step 5: Commit**

```bash
git add src-tauri index.html src/main.tsx package.json vite.config.ts scripts/build-tracker.ps1
git commit -m "feat: add tauri shell and launch handshake"
```

---

## Task 4: Game discovery, exe ranking and PE metadata

**Files:**
- Create: `src-tauri/src/scan/{mod,discover,rank,metadata}.rs`
- Test: inline unit tests + `src-tauri/tests/discover.rs`

**Interfaces:**
- Consumes: `core::models::{LaunchCandidate, InstallationStatus}`.
- Produces: `discover(root) -> Vec<FolderCandidate>`, `rank(folder_name, exes) -> Ranked`, `read_pe(path) -> Option<PeInfo>`, `clean_title`, `default_working_dir`.

```rust
pub struct DiscoveredExe { pub game_dir: PathBuf, pub exe_path: PathBuf, pub depth: u32, pub size: u64 }
pub struct FolderCandidate { pub game_dir: PathBuf, pub exes: Vec<DiscoveredExe> }
pub struct PeInfo { pub product_name: Option<String>, pub company_name: Option<String>, pub version: Option<String> }
pub struct Ranked { pub chosen: Option<DiscoveredExe>, pub candidates: Vec<LaunchCandidate> }
pub fn discover(root: &Path) -> Result<Vec<FolderCandidate>, ScanError>;
pub fn rank(folder_name: &str, exes: &[DiscoveredExe]) -> Ranked;
pub fn read_pe(path: &Path) -> Option<PeInfo>;
pub fn clean_title(folder: &str) -> String;
pub fn default_working_dir(exe: &Path) -> PathBuf;
pub enum ScanError { RootUnavailable, Io(String), Parse(String) }
```

- [ ] **Step 1: Write failing ranking tests**

```rust
#[test]
fn prefers_exe_matching_folder_name() {
    let exes = vec![exe("AshenVale.exe", 0), exe("UnityCrashHandler64.exe", 1), exe("unins000.exe", 1)];
    assert_eq!(rank("Ashen Vale", &exes).chosen.unwrap().exe_path, Path::new("AshenVale.exe"));
}
#[test]
fn ambiguous_exes_need_choice() {
    let exes = vec![exe("Ashen Vale.exe", 0), exe("AshenVale.exe", 0)];
    let r = rank("Ashen Vale", &exes);
    assert!(r.chosen.is_none());
    assert_eq!(r.candidates.len(), 2);
}
#[test]
fn strips_repack_suffixes() {
    assert_eq!(clean_title("Ashen Vale [Repack] v1.2 (2024)"), "Ashen Vale");
}
#[test]
fn clean_title_keeps_cyrillic() {
    assert_eq!(clean_title("Стальная Тень v2.0"), "Стальная Тень");
}
```

- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher scan::rank`  
Expected: FAIL.

- [ ] **Step 3: Implement rank, metadata and discovery**

Apply the weights from spec §7. Hard-skip names matching `unins|setup|install|vc_redist|dxsetup|directx|dotnet|crash|helper|updater`; skip `.bat/.cmd/.lnk`; validate PE with `pelite`. Depth limit 3; skip known installer dirs; skip symlinks. `default_working_dir` returns the exe parent.

- [ ] **Step 4: Run ranking tests to verify they pass**

Run: `cargo test -p antropic-launcher scan::rank`  
Expected: PASS.

- [ ] **Step 5: Write failing discovery integration test**

```rust
#[test]
fn discovers_games_with_cyrillic_paths_and_depth() {
    let root = tempdir().unwrap();
    let game = root.path().join("Стальная Тень");
    fs::create_dir_all(game.join("Binaries/Win64")).unwrap();
    copy_test_exe(&game.join("Binaries/Win64/SteelShade.exe"));
    copy_test_exe(&game.join("unins000.exe"));
    let folders = discover(root.path()).unwrap();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].exes.len(), 2);
    assert_eq!(rank("Стальная Тень", &folders[0].exes).chosen.unwrap().depth, 2);
}
```

Use `std::env::current_exe()` as the valid PE source. Add cases for depth 4 ignored, invalid `.exe` ignored, and `cwd == exe.parent()`.

- [ ] **Step 6: Implement/fix discovery, run tests, commit**

Run: `cargo test -p antropic-launcher scan`  
Expected: PASS.

```bash
git add src-tauri/src/scan src-tauri/tests/discover.rs
git commit -m "feat: add game discovery, exe ranking and pe metadata"
```

---

## Task 5: Covers, accent color and folder size

**Files:**
- Create: `src-tauri/src/images.rs`
- Test: inline tests

**Interfaces:**
- Consumes: nothing DB-related.
- Produces: `find_local_cover`, `import_cover`, `accent_from_image`, `folder_size`, `CoverFiles`.

```rust
pub struct CoverFiles { pub cover: PathBuf, pub backdrop: PathBuf, pub accent: String }
pub fn find_local_cover(game_dir: &Path) -> Option<PathBuf>;
pub fn import_cover(src: &Path, out_dir: &Path) -> Result<CoverFiles, ImageError>;
pub fn accent_from_image(img: &DynamicImage) -> String;
pub fn folder_size(path: &Path) -> u64;
```

- [ ] **Step 1: Write failing image tests**

```rust
#[test]
fn imports_cover_as_600x800_webp_and_backdrop_64() {
    let src = solid_png(1200, 1200, Rgb([200, 40, 40]));
    let out = import_cover(&src, &tmp.path().join("covers/g1")).unwrap();
    assert_eq!(image::open(&out.cover).unwrap().dimensions(), (600, 800));
    assert_eq!(image::open(&out.backdrop).unwrap().dimensions(), (64, 64));
}
#[test]
fn picks_red_accent_for_red_cover() {
    let hex = accent_from_image(&solid_image(Rgb([200, 40, 40])));
    assert!(hex.starts_with('#'));
    assert!(hue_of(&hex) < 20.0 || hue_of(&hex) > 340.0);
}
#[test]
fn local_cover_prefers_cover_over_folder() { /* cover.png beats folder.jpg */ }
#[test]
fn folder_size_sums_files_recursively() { /* 3 files -> 3 * 100 bytes */ }
#[test]
fn rejects_oversized_cover() { /* 25 MB file -> Err(TooLarge) */ }
```

- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher images`  
Expected: FAIL.

- [ ] **Step 3: Implement with `image` crate**

Center-crop to 3:4, resize 600×800, save WebP q82; backdrop 64×64 with `imageops::blur`, WebP q70. Reject inputs larger than 20 MB or with a side above 8000 px. Accent: downscale to 32×32, 12 hue bins, skip saturation < 0.25 and lightness outside 0.15–0.85, pick the most frequent bin; fallback to a deterministic hue from the title. Ensure the accent is usable with dark text (`#0b0c0f`): if luminance < 0.45, lighten it.

- [ ] **Step 4: Run tests and commit**

Run: `cargo test -p antropic-launcher images`  
Expected: PASS.

```bash
git add src-tauri/src/images.rs
git commit -m "feat: add cover import, accent extraction and folder size"
```

---

## Task 6: Scanner persistence, missing games, relink and duplicates

**Files:**
- Create: `src-tauri/src/scan/apply.rs`
- Test: `src-tauri/tests/scan_apply.rs`

**Interfaces:**
- Consumes: `discover`, `rank`, `read_pe`, `clean_title`, `import_cover`, core DB.
- Produces: `apply_scan(conn, root, scanned, complete, now) -> ScanSummary`, `apply_exe_choice(conn, game_id, exe_path, now) -> Result<(), ScanError>`, `path_key`.

```rust
pub struct ScannedGame {
    pub folder_name: String,
    pub game_dir: PathBuf,
    pub chosen: Option<DiscoveredExe>,
    pub candidates: Vec<LaunchCandidate>,
    pub pe: Option<PeInfo>,
    pub cover: Option<CoverFiles>,
}
pub struct ScanSummary { pub added: u32, pub updated: u32, pub missing: u32, pub needs_choice: u32, pub errors: Vec<String> }
pub fn apply_scan(conn: &mut Connection, root: &Path, scanned: &[ScannedGame], complete: bool, now: DateTime<Utc>) -> Result<ScanSummary, ScanError>;
pub fn apply_exe_choice(conn: &mut Connection, game_id: &str, exe_path: &Path, now: DateTime<Utc>) -> Result<(), ScanError>;
pub fn path_key(path: &Path) -> String; // lowercase, forward slashes, no trailing slash
```

- [ ] **Step 1: Write failing initial/missing/move/duplicate tests**

```rust
#[test]
fn first_scan_adds_games_and_rescan_does_not_duplicate() {
    // 2 folders -> added=2; second apply -> added=0, no duplicate titles
}
#[test]
fn missing_folder_keeps_game_and_sessions() {
    // scan, add 3600s session, remove folder, apply complete=true
    // game still exists; installation.status == Missing; stats.total_sec == 3600
}
#[test]
fn moved_folder_keeps_game_id() {
    // scan A, record id, rename A -> B, apply; same game id, path B, stats kept
}
#[test]
fn second_copy_is_a_separate_game() {
    // scan A, copy A -> C while A still exists, apply
    // two installed games, two ids, stats not mixed
}
```

- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher --test scan_apply`  
Expected: FAIL.

- [ ] **Step 3: Implement two-phase apply**

Check `root` exists and is readable first; if not, return `Err` and change nothing. Build the set of `${path_key}` for all found exes. For each `ScannedGame`: match by exact exe key; then `fingerprint_strong`; then `fingerprint_weak`, but only against installations whose old path is **not** in the found set. Insert new game with UUID; update existing game fields unless in `manual_fields`; update installation fields unless in `manual_install_fields`; store `needs_choice` + candidates when no exe chosen. After the loop, if `complete`, mark installations under `root` not seen as `missing`; otherwise leave them. Update `last_seen_at`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p antropic-launcher --test scan_apply`  
Expected: PASS.

- [ ] **Step 5: Add failing tests for manual fields, needs_choice and unavailable root**

```rust
#[test]
fn manual_title_and_exe_survive_rescan() { /* edit title, args, cwd, rescan, assert unchanged */ }
#[test]
fn ambiguous_exe_stores_candidates_and_choice_wins() {
    // apply needs_choice; assert launch_candidates len 2
    // apply_exe_choice; assert status Installed, exe_path chosen, manual_install_fields contains exe_path
}
#[test]
fn unavailable_root_changes_nothing() { /* remove root, apply -> Err; statuses unchanged */ }
#[test]
fn incomplete_scan_does_not_mark_missing() { /* complete=false; status unchanged */ }
```

- [ ] **Step 6: Implement, run all scanner tests, commit**

Run: `cargo test -p antropic-launcher --test scan_apply`  
Expected: PASS.

```bash
git add src-tauri/src/scan/apply.rs src-tauri/tests/scan_apply.rs
git commit -m "feat: persist scans with missing, relink and duplicate handling"
```

---

## Task 7: Library and game read/write API

**Files:**
- Create: `src-tauri/src/{dto,library,commands}.rs` (extend `commands.rs`)
- Test: `src-tauri/tests/api_library.rs`

**Interfaces:**
- Consumes: core DB, `images`, `scan::apply_exe_choice`.
- Produces: commands `list_games`, `get_game`, `update_game`, `set_game_cover`, `toggle_favorite`, `choose_exe`, `relink_game`, `delete_game`; DTOs `GameCardDto`, `GamePageDto`, `GameDto`, `InstallationDto`, `StatsDto`, `SessionDto`, `CandidateDto`.

```rust
#[tauri::command] fn list_games(state: State<AppState>) -> Result<Vec<GameCardDto>, AppError>;
#[tauri::command] fn get_game(state: State<AppState>, id: String) -> Result<GamePageDto, AppError>;
#[tauri::command] fn update_game(state: State<AppState>, id: String, patch: UpdateGameDto) -> Result<GamePageDto, AppError>;
#[tauri::command] fn set_game_cover(state: State<AppState>, id: String, path: String) -> Result<GamePageDto, AppError>;
#[tauri::command] fn toggle_favorite(state: State<AppState>, id: String) -> Result<bool, AppError>;
#[tauri::command] fn choose_exe(state: State<AppState>, id: String, path: String) -> Result<GamePageDto, AppError>;
#[tauri::command] fn relink_game(state: State<AppState>, id: String, exe: String) -> Result<GamePageDto, AppError>;
#[tauri::command] fn delete_game(state: State<AppState>, id: String) -> Result<(), AppError>;
```

```rust
pub struct UpdateGameDto { pub title: Option<String>, pub description: Option<String>, pub notes: Option<String>, pub tags: Option<Vec<String>> }
pub struct CandidateDto { pub path: String, pub score: i32, pub product_name: Option<String>, pub size: u64 }
```

Use `#[serde(rename_all = "camelCase")]` on every DTO. `GameCardDto.status` is `"installed" | "missing" | "needsChoice"`. `update_game` accepts optional `title`, `description`, `notes`, `tags`; only `Some` fields change and each is appended to `manual_fields`. Empty title is an error. `choose_exe` only accepts a path from `launch_candidates`. `relink_game` validates that the exe exists and updates path/cwd/fingerprints, status, and `manual_install_fields`.

- [ ] **Step 1: Write failing DTO/query tests**

```rust
#[test]
fn list_games_includes_stats_and_status() {
    // game + 2 sessions (3600 Ended, 60 Failed) + installation Missing
    // assert totalSec == 3600, sessionCount == 1, status == "missing"
}
#[test]
fn get_game_returns_last_ten_sessions_newest_first() { /* insert 12, assert 10 and order */ }
```

- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher --test api_library`  
Expected: FAIL.

- [ ] **Step 3: Implement DTO mapping and read commands**

Map installation status to camelCase strings. `GameCardDto` carries `id`, `title`, `coverFile`, `accent`, `totalSec`, `sessionCount`, `lastPlayed`, `addedAt`, `status`, `favorite`. Convert paths to absolute `String` for `coverFile`, `backdropFile`, `rootPath`, `exePath`, `workingDir`. Convert timestamps to RFC3339. `needsChoice` is true when status is `needs_choice`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p antropic-launcher --test api_library`  
Expected: PASS.

- [ ] **Step 5: Add failing edit/cover/relink/delete tests**

```rust
#[test]
fn update_marks_manual_fields_and_survives_rescan() { /* title, description; rescan; unchanged */ }
#[test]
fn choose_exe_rejects_a_path_outside_candidates() { /* error code invalid_candidate */ }
#[test]
fn relink_missing_game_keeps_game_id_and_stats() { /* status installed, stats same */ }
#[test]
fn delete_game_removes_sessions() { /* stats empty, game gone */ }
#[test]
fn invalid_empty_title_is_rejected() { /* AppError code invalid_title */ }
```

- [ ] **Step 6: Implement write commands, run tests, commit**

Run: `cargo test -p antropic-launcher --test api_library`  
Expected: PASS.

```bash
git add src-tauri/src/dto.rs src-tauri/src/library.rs src-tauri/src/commands.rs src-tauri/tests/api_library.rs
git commit -m "feat: add library and game api"
```

---

## Task 8: Settings, stats, root validation, backups and scan service

**Files:**
- Modify: `src-tauri/src/{settings,stats,commands}.rs`
- Create: `src-tauri/src/scan/service.rs`
- Test: `src-tauri/tests/api_system.rs`, `src-tauri/tests/scan_service.rs`

**Interfaces:**
- Consumes: core DB, scanner pipeline.
- Produces: commands `get_settings`, `set_settings`, `get_stats`, `scan_library`, `cancel_scan`, `refresh_install_size`, `launch_untracked`, `make_backup`, `open_data_folder`, `open_logs`, `initial_route`; `run_scan(conn, root, cancel, progress, now)`; event `game:size` with `{ gameId, bytes }`.

```rust
pub struct SettingsDto { pub root_path: Option<String>, pub after_launch: String, pub return_after_game: bool, pub data_dir: String, pub db_path: String, pub app_version: String }
pub struct SettingsPatchDto { pub root_path: Option<String>, pub after_launch: Option<String>, pub return_after_game: Option<bool> }
pub struct StatsPageDto { pub total_sec: i64, pub games_played: i64, pub session_count: i64, pub average_sec: i64, pub top: Vec<TopGameDto>, pub recent: Vec<RecentSessionDto> }
pub fn validate_root(path: &Path) -> Result<PathBuf, AppError>;
pub fn run_scan(conn: &mut Connection, root: &Path, cancel: &AtomicBool, progress: impl FnMut(ScanProgress), now: DateTime<Utc>) -> Result<ScanSummary, ScanError>;
pub fn refresh_install_size(conn: &Connection, game_id: &str, now: DateTime<Utc>) -> Result<Option<u64>, DbError>;
```

```rust
pub struct ScanProgress { pub phase: String, pub checked: u32, pub found: u32, pub total: Option<u32> }
pub struct TopGameDto { pub id: String, pub title: String, pub total_sec: i64 }
pub struct RecentSessionDto { pub game_id: String, pub game_title: String, pub started_at: String, pub duration_sec: i64, pub status: String }
```

- [ ] **Step 1: Write failing settings/root/stats tests**

```rust
#[test]
fn rejects_system_roots_case_insensitively() {
    assert!(validate_root(Path::new(r"C:\")).is_err());
    assert!(validate_root(Path::new(r"c:\windows")).is_err());
    assert!(validate_root(Path::new(r"C:\Program Files")).is_err());
    assert!(validate_root(&tempdir().unwrap().path()).is_ok());
}
#[test]
fn settings_round_trip() { /* root, close/keep, return flag */ }
#[test]
fn stats_filter_by_period_and_exclude_failed() {
    // sessions 10 and 40 days old, 3600 and 1800 Ended, plus Failed
    // 30 days -> total 3600; all -> 5400
}
```

- [ ] **Step 2: Run and verify failure**

Run: `cargo test -p antropic-launcher --test api_system`  
Expected: FAIL.

- [ ] **Step 3: Implement settings, root validation and stats**

Normalize the root with `canonicalize`; reject drive roots and `C:\Windows`, `C:\Program Files`, `C:\Program Files (x86)`, `C:\ProgramData` (case-insensitive). Store settings in the `settings` table. Period is days or `None`. `average_sec` is total divided by sessions with duration > 0; zero when empty. `launch_untracked` validates that the game is installed and calls `ShellExecuteW` with the `runas` verb; it never creates a session. Its invalid/missing-id path is unit-tested; the UAC prompt is manual.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p antropic-launcher --test api_system`  
Expected: PASS.

- [ ] **Step 5: Write failing folder-size cache test**

```rust
#[test]
fn size_cache_recomputes_after_24h() {
    // temp folder 300 bytes; refresh -> Some(300), size_checked_at set
    // set size_checked_at = now - 25h, change folder, refresh -> new value
}
```

- [ ] **Step 6: Implement `refresh_install_size` and the event**

If `size_checked_at` is younger than 24 hours, return the cached `install_size_bytes`. Otherwise walk the folder with `folder_size`, update the installation, and return the value. The command runs it in a background thread and emits `game:size` so the page can replace «…».

- [ ] **Step 7: Write failing scan service tests**

```rust
#[test]
fn scan_emits_progress_and_marks_missing_only_when_complete() { /* 2 folders, cancel after first -> no missing */ }
#[test]
fn unavailable_root_returns_error_without_db_changes() { /* rename root before run */ }
#[test]
fn backup_keeps_five_newest_files() { /* create 6, run retention */ }
```

- [ ] **Step 8: Implement scan service, backup retention and commit**

`run_scan` checks root availability, discovers, ranks, imports covers, applies with `complete = !cancel && !errors`; progress callback receives `{phase, checked, found, total}`. `scan_library` spawns a thread with a cancellation token from `AppState` and emits `scan:progress`, `scan:done`, `scan:error`. `ensure_daily_backup` runs in Tauri `setup`: if the newest backup is older than 24 hours, copy the DB via `rusqlite::backup` and prune to five.

Run: `cargo test -p antropic-launcher --test scan_service`  
Expected: PASS.

```bash
git add src-tauri/src/settings.rs src-tauri/src/stats.rs src-tauri/src/scan/service.rs src-tauri/src/commands.rs src-tauri/tests/api_system.rs src-tauri/tests/scan_service.rs
git commit -m "feat: add settings, stats, backups and scan service"
```

---

## Task 9: React shell, routing, API client and onboarding

**Files:**
- Create/Replace: `package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`, `.env.mock`
- Create: `src/main.tsx`, `src/App.tsx`, `src/router.tsx`
- Create: `src/api/{client,types,mock}.ts`
- Create: `src/components/{AppShell,Sidebar,Topbar,Button,Toast,EmptyState}.tsx`
- Create: `src/pages/OnboardingPage.tsx`
- Create: `src/hooks/useToasts.tsx`
- Create: `src/styles/{tokens,app}.css`, `src/i18n/ru.ts`
- Test: `src/App.test.tsx`, `src/api/client.test.ts`
- Create: `tests/ui/shot.py`

**Interfaces:**
- Consumes: Tauri commands from Tasks 7–8.
- Produces: typed `api` client; mock mode `VITE_MOCK=1`; routes `/onboarding`, `/`, `/game/:id`, `/stats`, `/settings`.

```ts
export type InstallationStatus = "installed" | "missing" | "needsChoice";
export interface GameCard { id: string; title: string; coverFile: string | null; accent: string | null; totalSec: number; sessionCount: number; lastPlayed: string | null; addedAt: string; status: InstallationStatus; favorite: boolean; }
export interface Settings { rootPath: string | null; afterLaunch: "close" | "keep"; returnAfterGame: boolean; dataDir: string; dbPath: string; appVersion: string; }
export const api = {
  getSettings, setSettings, listGames, getGame, updateGame, setGameCover,
  toggleFavorite, chooseExe, relinkGame, deleteGame, getStats,
  scanLibrary, cancelScan, launchGame, makeBackup, initialRoute,
  refreshInstallSize, onGameSize, launchUntracked, uiReady,
  pickRootFolder, pickImage, openDataFolder, openLogs, toAssetUrl, closeWindow,
};
```

Define `GamePage`, `Installation`, `Session`, `StatsPage` interfaces mirroring the Rust DTOs (`game`, `installation`, `stats`, `sessions`; installation includes `candidates`, `manualFields`, `installSizeBytes`).

- [ ] **Step 1: Write failing onboarding/shell tests**

```tsx
it("shows onboarding when rootPath is null", async () => {
  mockApi.getSettings.mockResolvedValue({ ...settings, rootPath: null });
  render(<App />);
  expect(await screen.findByText("Выберите папку с играми")).toBeInTheDocument();
});
it("shows library when rootPath exists", async () => { /* heading "Библиотека" */ });
```

- [ ] **Step 2: Run and verify failure**

Run: `npm test`  
Expected: FAIL — app/API modules do not exist.

- [ ] **Step 3: Implement the client, shell and onboarding**

`api/client.ts` checks `import.meta.env.VITE_MOCK === "1"` and delegates to `mock.ts`; otherwise calls `invoke`. `toAssetUrl` uses `convertFileSrc`. `closeWindow` uses `getCurrentWindow().close()`. `pickRootFolder` uses the dialog plugin. `onGameSize` wraps `listen("game:size")` and returns an unlisten function. Onboarding calls `setSettings({ rootPath })` then `scanLibrary()` and navigates to `/`. The shell renders sidebar, topbar, search input, and children. Toasts are a context with `push(kind, message)`. The shell root has `data-testid="app"`. `App` calls `api.uiReady()` once on mount.

`package.json` scripts: `dev`, `dev:mock` (`vite --mode mock`), `build` (`tsc -b && vite build`), `test` (`vitest run`), `typecheck` (`tsc --noEmit`), `tauri`. Dependencies: `react`, `react-dom`, `react-router-dom`, `@tanstack/react-virtual`, `lucide-react`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`; dev: `vite`, `typescript`, `vitest`, `jsdom`, `@testing-library/react`, `@testing-library/user-event`, `@testing-library/jest-dom`, `@tauri-apps/cli`. `.env.mock` contains `VITE_MOCK=1`.

- [ ] **Step 4: Run tests and typecheck**

Run: `npm test && npm run typecheck`  
Expected: PASS.

- [ ] **Step 5: Visual check of the shell**

Create `tests/ui/shot.py`:

```python
import sys
from playwright.sync_api import sync_playwright
url, out = sys.argv[1], sys.argv[2]
with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={"width": 1400, "height": 1000})
    page.goto(url)
    page.wait_for_selector("[data-testid=app]")
    page.screenshot(path=out, full_page=True)
    b.close()
```

Run: `npm run dev:mock` in one terminal, then
`& "$HOME\.config\opencode\tools\playwright-venv\Scripts\python.exe" tests/ui/shot.py http://localhost:1420 docs/verification/onboarding.png`  
Inspect the PNG; fix layout before continuing.

- [ ] **Step 6: Commit**

```bash
git add package.json package-lock.json tsconfig.json vite.config.ts index.html src tests/ui scripts
git commit -m "feat: add react shell, api client and onboarding"
```

---

## Task 10: Library page with search, filters, sorting and virtualization

**Files:**
- Create: `src/lib/library.ts`, `src/hooks/useLibrary.ts`
- Create: `src/pages/LibraryPage.tsx`, `src/components/{GameCard,Cover}.tsx`
- Test: `src/lib/library.test.ts`, `src/pages/LibraryPage.test.tsx`

**Interfaces:**
- Consumes: `api.listGames`, `api.launchGame`, `api.toAssetUrl`.
- Produces: pure `filterGames`, `searchGames`, `sortGames`; `useLibrary()`; `LibraryPage`.

```ts
export type Filter = "all" | "installed" | "missing" | "favorites";
export type Sort = "title" | "lastPlayed" | "totalSec" | "added";
export function filterGames(games: GameCard[], filter: Filter): GameCard[];
export function searchGames(games: GameCard[], query: string): GameCard[];
export function sortGames(games: GameCard[], sort: Sort): GameCard[];
```

- [ ] **Step 1: Write failing pure-function tests**

```ts
const games = [card("Стальная Тень", "missing", 65880), card("Ashen Vale", "installed", 153720), card("Neon Drift", "installed", 40320)];
expect(filterGames(games, "missing").map(g => g.title)).toEqual(["Стальная Тень"]);
expect(filterGames([{ ...games[0], favorite: true }, games[1]], "favorites").map(g => g.title)).toEqual(["Стальная Тень"]);
expect(searchGames(games, "тень").map(g => g.title)).toEqual(["Стальная Тень"]);
expect(sortGames(games, "title").map(g => g.title)).toEqual(["Ashen Vale", "Neon Drift", "Стальная Тень"]);
```

- [ ] **Step 2: Run and verify failure**

Run: `npm test -- src/lib/library.test.ts`  
Expected: FAIL.

- [ ] **Step 3: Implement filtering and sorting**

Use `toLocaleLowerCase("ru")` for search and `new Intl.Collator("ru", { numeric: true, sensitivity: "base" })` for titles. `needsChoice` counts as installed. `lastPlayed` sorts `null` last.

- [ ] **Step 4: Run tests to verify they pass**

Run: `npm test -- src/lib/library.test.ts`  
Expected: PASS.

- [ ] **Step 5: Write failing page tests**

```tsx
it("renders six cards and opens a game", async () => {
  render(<LibraryPage />);
  expect(await screen.findAllByTestId("game-card")).toHaveLength(6);
  await user.click(screen.getByText("Ashen Vale"));
  expect(mockNavigate).toHaveBeenCalledWith("/game/ashen");
});
it("shows the missing badge and disables direct play", async () => { /* badge "Не найдена" */ });
it("toggles favorite from the card", async () => { /* star click -> api.toggleFavorite */ });
it("shows an empty state with no games", async () => { /* "Игр пока нет" */ });
```

- [ ] **Step 6: Implement the grid with `@tanstack/react-virtual`**

Measure the container with `ResizeObserver`, compute `columns = max(1, floor(width / 168))`, virtualize rows with `estimateSize: () => 250`, `overscan: 3`. Cards use a 3:4 cover, `loading="lazy"`, gradient fallback, badge, star and hover play button. For `needsChoice`, the play button navigates to the page instead of launching. The sidebar "Недавние" links to `/?sort=lastPlayed`, "Избранное" to `/?filter=favorites`; the page reads them from `useSearchParams`.

- [ ] **Step 7: Run tests, typecheck and visual check**

Run: `npm test && npm run typecheck`  
Screenshot: `docs/verification/library.png`. Inspect it; compare with the mockup.

- [ ] **Step 8: Commit**

```bash
git add src/lib/library.ts src/hooks/useLibrary.ts src/pages/LibraryPage.tsx src/components/GameCard.tsx src/components/Cover.tsx src/lib/library.test.ts src/pages/LibraryPage.test.tsx
git commit -m "feat: add virtualized library with search and filters"
```

---

## Task 11: Game page, theming, editing, missing and needs-choice states

**Files:**
- Create: `src/lib/{format,initials,theme}.ts`
- Create: `src/pages/GamePage.tsx`
- Create: `src/components/{Dialog,GameHero,SessionsTable}.tsx`
- Create: `src/hooks/useGame.ts`
- Test: `src/lib/format.test.ts`, `src/lib/initials.test.ts`, `src/pages/GamePage.test.tsx`

**Interfaces:**
- Consumes: `api.getGame`, `updateGame`, `setGameCover`, `chooseExe`, `relinkGame`, `deleteGame`, `toggleFavorite`, `launchGame`.
- Produces: `formatDuration(sec)`, `formatLastPlayed(iso)`, `initials(title)`, `accentFromTitle(title)`, `GamePage`.

```ts
export function formatDuration(sec: number): string; // "42,7 ч", "46 мин"
export function initials(title: string): string;    // "Ashen Vale" -> "AV", "Стальная Тень" -> "СТ"
export function accentFromTitle(title: string): string; // stable "#rrggbb"
```

- [ ] **Step 1: Write failing format/initials tests**

```ts
expect(formatDuration(153720)).toBe("42,7 ч");
expect(formatDuration(2760)).toBe("46 мин");
expect(formatDuration(0)).toBe("0 мин");
expect(initials("Ashen Vale")).toBe("AV");
expect(initials("Стальная Тень")).toBe("СТ");
expect(initials("Driftwood")).toBe("DR");
expect(accentFromTitle("Ashen Vale")).toBe(accentFromTitle("Ashen Vale"));
```

- [ ] **Step 2: Run and verify failure**

Run: `npm test -- src/lib/format.test.ts src/lib/initials.test.ts`  
Expected: FAIL.

- [ ] **Step 3: Implement formatting and theming helpers**

Use `Intl.NumberFormat("ru-RU", { maximumFractionDigits: 1 })` for hours; `Math.round(sec / 60)` for minutes. `initials` takes the first two words or the first two letters. `accentFromTitle` hashes the title to a hue and returns `hsl(...)` converted to hex or an `hsl()` string accepted by CSS variables.

- [ ] **Step 4: Run tests to verify they pass**

Run: `npm test -- src/lib/format.test.ts src/lib/initials.test.ts`  
Expected: PASS.

- [ ] **Step 5: Write failing page-state tests**

```tsx
it("disables play for a missing game and keeps stats", async () => {
  mockApi.getGame.mockResolvedValue(missingGame());
  renderGame("steel");
  expect(await screen.findByText("Игра не найдена")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /не найдена/i })).toBeDisabled();
  expect(screen.getByText("18,3 ч")).toBeInTheDocument();
});
it("shows exe candidates for needsChoice", async () => { /* two buttons, choose calls api.chooseExe */ });
it("saves edited title and marks it manual", async () => { /* dialog, save, api.updateGame called */ });
```

- [ ] **Step 6: Implement the page**

Set CSS variables on the page root: `--accent`, `--cover` (asset URL or gradient), `--backdrop`. Hero with blurred backdrop, cover, title, favorite star, chips, play/folder/more. Missing banner with relink. Needs-choice candidate list. Stats card, install details, last 10 sessions. If `installSizeBytes` is null, call `refreshInstallSize(id)` and subscribe to `game:size`; show «…» until the event arrives. Edit dialog writes title/description/notes/tags; cover upload uses `pickImage`. Delete confirmation includes total time.

- [ ] **Step 7: Run tests, typecheck and visual check**

Run: `npm test && npm run typecheck`  
Screenshot `docs/verification/game-missing.png` for the missing state and `game-installed.png` for Ashen Vale. Inspect both.

- [ ] **Step 8: Commit**

```bash
git add src/lib/format.ts src/lib/initials.ts src/lib/theme.ts src/pages/GamePage.tsx src/components/Dialog.tsx src/components/GameHero.tsx src/components/SessionsTable.tsx src/hooks/useGame.ts src/lib/*.test.ts src/pages/GamePage.test.tsx
git commit -m "feat: add game page with theming, editing and missing states"
```

---

## Task 12: Statistics and settings pages

**Files:**
- Create: `src/pages/{StatsPage,SettingsPage}.tsx`
- Create: `src/hooks/useStats.ts`
- Test: `src/pages/StatsPage.test.tsx`, `src/pages/SettingsPage.test.tsx`

**Interfaces:**
- Consumes: `api.getStats`, `api.getSettings`, `api.setSettings`, `api.scanLibrary`, `api.makeBackup`, `api.openDataFolder`, `api.openLogs`.
- Produces: stats and settings screens.

- [ ] **Step 1: Write failing stats tests**

```tsx
it("renders summary, top five and recent ten", async () => { /* mock 6 top games, assert 5 rows */ });
it("switches period and refetches", async () => { /* click "30 дней", api.getStats called with 30 */ });
it("shows an empty state without sessions", async () => { /* "Пока нет ни одной сессии" */ });
```

- [ ] **Step 2: Run and verify failure**

Run: `npm test -- src/pages/StatsPage.test.tsx`  
Expected: FAIL.

- [ ] **Step 3: Implement the stats page**

Period toggle, four summary numbers, top-5 CSS bars, recent 10 table. Use `formatDuration` and `Intl.DateTimeFormat("ru-RU")`. No chart library.

- [ ] **Step 4: Write failing settings tests**

```tsx
it("loads and saves after-launch mode", async () => { /* radio "Оставить открытым" -> api.setSettings */ });
it("shows root validation error", async () => { /* api.setSettings rejects; toast text */ });
it("starts a scan and shows progress events", async () => { /* mock listen -> progress 12/34 */ });
```

- [ ] **Step 5: Implement the settings page**

Root path + "Выбрать папку" + "Сканировать", after-launch radio, return toggle, data folder, backup, logs, about. Scan progress from Tauri events via `listen("scan:progress")`; cancel calls `cancelScan`. In mock mode, simulate progress with a timer.

- [ ] **Step 6: Run tests, typecheck and visual check**

Run: `npm test && npm run typecheck`  
Screenshots `docs/verification/stats.png`, `docs/verification/settings.png`.

- [ ] **Step 7: Commit**

```bash
git add src/pages/StatsPage.tsx src/pages/SettingsPage.tsx src/hooks/useStats.ts src/pages/StatsPage.test.tsx src/pages/SettingsPage.test.tsx
git commit -m "feat: add stats and settings pages"
```

---

## Task 13: Launch UI, close/keep behavior, auto-return and error states

**Files:**
- Create: `src/hooks/useLaunch.ts`
- Modify: `src/pages/GamePage.tsx`, `src/App.tsx`, `src/api/client.ts`
- Test: `src/hooks/useLaunch.test.tsx`, `src/App.test.tsx`

**Interfaces:**
- Consumes: `api.launchGame`, `api.getSettings`, `api.getGame`, `api.closeWindow`, `api.initialRoute`.
- Produces: `useLaunch(gameId)` with `{ state, launch }`; initial route handling; error toast.

```ts
type LaunchState = "idle" | "launching" | "running";
export function useLaunch(gameId: string): { state: LaunchState; launch: () => Promise<void> };
```

- [ ] **Step 1: Write failing launch tests**

```tsx
it("closes the window when launch returns running and mode is close", async () => {
  mockApi.launchGame.mockResolvedValue({ status: "running", sessionId: "s1" });
  mockApi.getSettings.mockResolvedValue({ ...settings, afterLaunch: "close" });
  const { result } = renderHook(() => useLaunch("g1"));
  await act(() => result.current.launch());
  expect(mockApi.closeWindow).toHaveBeenCalled();
});
it("stays open and shows an error on timeout", async () => { /* status timeout -> toast */ });
it("keeps polling while running in keep mode", async () => { /* vi.useFakeTimers; status ended after 2 ticks */ });
```

- [ ] **Step 2: Run and verify failure**

Run: `npm test -- src/hooks/useLaunch.test.tsx`  
Expected: FAIL.

- [ ] **Step 3: Implement the hook and wire the play buttons**

On `running` + `close`, call `closeWindow`; on `failed`/`timeout`, toast the error and reset to `idle`; on `running` + `keep`, poll `getGame` every 2 s until the latest session is no longer `running`, then refresh and reset. If `failed` carries `elevation_required`, show a dialog: «Игра требует прав администратора. Запустить без учёта времени?» with a button that calls `api.launchUntracked(id)`. Add a "В игре" state to the game page and card. In `App.tsx`, call `api.initialRoute()` once; navigate to `/game/:id` and show an error toast if present. Register `tauri-plugin-single-instance` in `src-tauri/src/lib.rs`: on a second launch, focus the existing window and emit `open-game` with the parsed id; `App.tsx` listens to `open-game` and navigates. Add the plugin's Rust dependency and capability.

- [ ] **Step 4: Run tests and typecheck**

Run: `npm test && npm run typecheck`  
Expected: PASS.

- [ ] **Step 5: End-to-end smoke with the real tracker**

1. `cargo build -p antropic-tracker --features test-fixtures --bin test-game` and `scripts/build-tracker.ps1`.
2. Create `%TEMP%\antropic-e2e\Games\Stub`, copy `target/debug/test-game.exe` there as `StubGame.exe`.
3. Set the root in settings, scan, open the game page, press "Играть".
4. Expected: window closes; `antropic-tracker.exe` and `StubGame.exe` are running; after the stub exits, the window returns to the game page with a new session.
5. Measure: `Get-Process antropic-tracker | Select-Object WorkingSet64`; `Get-Counter '\Process(antropic-tracker)\% Processor Time'`; record in `docs/verification.md`.
6. Launch the app twice; the second launch focuses the first window and navigates to the game page passed via `--game-id`.
7. Capture the return screen with windows-vision and inspect it.

- [ ] **Step 6: Commit**

```bash
git add src/hooks/useLaunch.ts src/hooks/useLaunch.test.tsx src/pages/GamePage.tsx src/App.tsx src/App.test.tsx src/api/client.ts
git commit -m "feat: wire launch, close/keep modes and auto-return"
```

---

## Task 14: Hardening, recovery, long paths and performance verification

**Files:**
- Modify: `src-tauri/src/{launch,scan/service,state}.rs`, `src/main.tsx`, `src/components/Topbar.tsx`
- Test: `crates/tracker/tests/recovery.rs`, `src-tauri/tests/recovery.rs`, `src-tauri/tests/paths.rs`, ignored perf test
- Create: `docs/verification.md`, `scripts/verify.ps1`

**Interfaces:**
- Consumes: everything above.
- Produces: verified recovery, root-unavailable banner, long-path support, performance numbers, acceptance checklist.

- [ ] **Step 1: Write failing tracker recovery test**

```rust
// crates/tracker/tests/recovery.rs
#[test]
fn killing_tracker_does_not_kill_game_and_session_is_interrupted() {
    // start tracker with test-game --sleep-ms 3000; wait for Running
    // kill tracker; assert test-game still exists; reconcile(now + 10 min)
    // assert session Interrupted and duration <= heartbeat delta
}
```

- [ ] **Step 2: Write failing root-unavailable test**

```rust
// src-tauri/tests/recovery.rs
#[test]
fn root_unavailable_does_not_mark_games_missing() {
    // add game; rename root; run_scan -> Err; all installations unchanged
}
```

- [ ] **Step 3: Run and verify failure**

Run: `cargo test -p antropic-tracker --features test-fixtures --test recovery`  
Expected: FAIL.  
Run: `cargo test -p antropic-launcher --test recovery`  
Expected: FAIL — behavior missing or test helper absent.

- [ ] **Step 4: Implement recovery and root-unavailable handling**

Ensure `run_scan` checks root before any write; `reconcile_sessions` is called in Tauri `setup`; the library shows a banner when the root is unavailable (a `rootAvailable` flag from settings/scan error) with "Игры не проверялись" and a retry button. A missing root must not change installation statuses.

- [ ] **Step 5: Run recovery tests to verify they pass**

Run: `cargo test -p antropic-tracker --features test-fixtures --test recovery`  
Expected: PASS.  
Run: `cargo test -p antropic-launcher --test recovery`  
Expected: PASS.

- [ ] **Step 6: Add long-path and Cyrillic tests**

```rust
#[test]
fn builds_request_for_a_280_char_path() { /* create nested dirs; assert build_request succeeds */ }
#[test]
fn discovers_game_in_cyrillic_path_with_spaces() { /* "D:\Игры\Стальная Тень" */ }
```

If a path fails, add a `verbatim_path` helper that prefixes absolute paths with `\\?\` before `CreateProcessW`. Run: `cargo test -p antropic-launcher --test paths`; expected PASS.

- [ ] **Step 7: Add and run the ignored performance test**

```rust
#[test] #[ignore]
fn scan_500_folders_under_two_seconds() {
    // create 500 dirs with hard links to the test exe
    // time discover + rank; assert < 2s
}
```

Run: `cargo test -p antropic-launcher --release scan_500_folders_under_two_seconds -- --ignored --nocapture`  
Record the actual milliseconds. If above target, profile `discover` before changing architecture.

- [ ] **Step 8: Verify single instance, backups, logs and DB corruption UX**

1. Launch the app twice; second launch focuses the first window.
2. Start the app; assert `backups/library-*.db` exists; create six backups and assert five remain.
3. Assert `logs/launcher-*.log` exists and contains the startup line.
4. Replace `library.db` with a text file; start the app; expected: error dialog with the path, no silent recreation.
5. Disconnect the root (rename the folder), rescan; expected banner and unchanged statuses.
6. Hash a game folder before and after a launch (`Get-FileHash -Recurse`); hashes must match.

- [ ] **Step 9: Run the full verification and write `docs/verification.md`**

Run: `scripts/verify.ps1` (cargo tests, npm test, typecheck, build) and the manual matrix. Fill the table from spec §15 with actual values: installer size, `cold_start_ms` from the launcher log, UI RAM via `Get-Process antropic-launcher | Select-Object WorkingSet64`, tracker RAM/CPU, 500-folder scan, and each acceptance item. Include screenshot paths. Do not claim a metric that was not measured.

- [ ] **Step 10: Commit**

```bash
git add src src-tauri scripts/verify.ps1 docs/verification.md
git commit -m "test: harden recovery, paths and performance; record verification"
```

---

## Task 15: Packaging, sidecar bundling, installer and README

**Files:**
- Modify: `src-tauri/tauri.conf.json`, `package.json`, `scripts/build-tracker.ps1`
- Create: `README.md`, `src-tauri/icons/*` (temporary)
- Create: `docs/verification/installer.md`

**Interfaces:**
- Consumes: built UI, tracker, migrations.
- Produces: NSIS installer, README, reproducible build.

- [ ] **Step 1: Configure the sidecar build**

`scripts/build-tracker.ps1`:

```powershell
param([switch]$Release)
$cargoArgs = @("build", "-p", "antropic-tracker")
if ($Release) { $cargoArgs += "--release" }
& cargo @cargoArgs
$src = if ($Release) { "target/release/antropic-tracker.exe" } else { "target/debug/antropic-tracker.exe" }
New-Item -ItemType Directory -Force src-tauri/binaries | Out-Null
Copy-Item $src src-tauri/binaries/antropic-tracker-x86_64-pc-windows-msvc.exe -Force
```

Set `bundle.externalBin = ["binaries/antropic-tracker"]` and `beforeBuildCommand: "npm run build && powershell -ExecutionPolicy Bypass -File scripts/build-tracker.ps1 -Release"`. Add `"build:tracker": "powershell -ExecutionPolicy Bypass -File scripts/build-tracker.ps1 -Release"` to `package.json`. Verify `resolve_tracker_path` finds the bundled binary next to the app exe in a release build.

- [ ] **Step 2: Configure NSIS and metadata**

`productName: "Antropic Launcher"`, `identifier: "com.antropic.launcher"`, version `0.1.0`, `bundle.targets: ["nsis"]`, per-user install, `webviewInstallMode: "downloadBootstrapper"`. Capabilities: dialog, opener, single-instance, window-state. Set a CSP with `default-src 'self'`; asset protocol scoped to `%LOCALAPPDATA%\AntropicLauncher\covers`. Add a temporary icon set (Tauri default is acceptable for 0.1; final branding is a separate pass).

- [ ] **Step 3: Build the installer**

Run: `npm run build:tracker && npm run tauri build`  
Expected: `src-tauri/target/release/bundle/nsis/Antropic Launcher_0.1.0_x64-setup.exe` exists. Record its size; target ≤ 20 MB.

- [ ] **Step 4: Install and smoke-test**

Install per-user, launch, choose a root with two stub games, scan, open a page, launch, confirm close/auto-return, uninstall. Set after-launch to "Оставить открытым" and confirm the window stays and updates when the stub exits. After uninstall, assert `%LOCALAPPDATA%\AntropicLauncher` remains (user data is not deleted).

- [ ] **Step 5: Write README**

Include: what it does; build prerequisites (Node 24, Rust stable MSVC, WebView2); `npm install`, `npm run tauri dev`, `npm run tauri build`; data location; limitations (unsigned exe/SmartScreen, games requiring admin run without tracking, breakaway games may end early, no auto-update, Windows 10 22H2+); offline behavior.

- [ ] **Step 6: Final verification and commit**

Run the full `scripts/verify.ps1` and the acceptance checklist one last time. Record the installer size, cold start and memory in `docs/verification/installer.md`.

```bash
git add src-tauri/tauri.conf.json package.json scripts/build-tracker.ps1 README.md src-tauri/icons docs/verification/installer.md
git commit -m "build: package nsis installer with tracker sidecar"
```

---

## Plan Self-Check

- **Spec coverage:** UX (Tasks 9–13), architecture/processes (2–3), data model (1, 6–8), scan (4–6), page template (11), tracker (2, 13–14), offline (global constraints), performance (14), stability (1–2, 6, 8, 14), security (3, 7, 15), acceptance (14–15).
- **Review Focus tests:** tracker killed (14), root unavailable (6, 14), move vs duplicate (6), tracker never starts (3, 13), Cyrillic/long paths (3, 4, 14).
- **Type consistency:** `GameCardDto`/`GamePageDto`/`SettingsDto` are camelCase and mirrored in `src/api/types.ts`; `LaunchRequest` fields are identical in tracker and launcher; `ScanSummary` fields match the service and UI.
- **Left to the implementer:** exact virtualizer CSS, animation timings, microcopy, icon artwork, crate patch versions, log line format.
