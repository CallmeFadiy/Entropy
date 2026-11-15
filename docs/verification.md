# Antropic Launcher — verification

Дата: 2026-11-15  
Ветка: `feat/antropic-launcher`  
Финальный установщик: `Antropic Launcher_0.1.0_x64-setup.exe`, 3 655 916 байт,
SHA-256 `60C8546C18AA096B69A4E6F555FDA69D4F7D4B1F8678C5968CB622143BA89094`.

## Автоматические тесты

| Проверка | Команда | Результат |
|---|---|---|
| Core: схема, сессии, отпечатки | `cargo test -p antropic-core` | 8 passed |
| Tracker: Job Object, heartbeat, журнал, UI | `cargo test -p antropic-tracker --features test-fixtures` | 11 passed (4 unit + 7 e2e) |
| Tracker: убийство трекера | `cargo test -p antropic-tracker --features test-fixtures --test recovery` | 1 passed |
| Launcher backend | `cargo test -p antropic-launcher` | 52 passed, 2 ignored (perf) |
| Perf: 500 папок | `cargo test -p antropic-launcher --release --test perf_scan -- --ignored --nocapture` | 2 passed |
| Frontend | `npm test` | 28 passed |
| Типы | `npm run typecheck` | pass |
| Сборка фронтенда | `npm run build` | pass |
| Rust-формат и clippy | `cargo fmt --check`, `cargo clippy -D warnings` | pass |
| Полный прогон | `scripts/verify.ps1` | All verification steps passed |

`scripts/verify.ps1` запускает всё перечисленное, включая release-замер скана.

## Замеры

| Метрика | Цель | Факт | Условия |
|---|---|---|---|
| Скан 500 папок: discover + rank | ≤ 2 с | **166.1 мс** | release, 500 папок, hard links |
| Полный скан 500 папок: `run_scan` | ≤ 2 с | **503.9 мс** | release, PE-чтение, БД, без обложек |
| Холодный старт | ≤ 1.5 с | **422 мс** (тёплый), **2.6–3.3 с** (первый запуск после установки) | release, `cold_start_ms`; первый запуск — AV-скан нового exe |
| Холодный старт с remote debugging | — | 2 797 мс | инструментальный запуск, не пользовательский сценарий |
| UI: основной процесс | — | 5.5 МБ private / 27 МБ working set | release |
| UI: всё дерево WebView2 | ≤ 150 МБ | **255.9 МБ private / 413.4 МБ working set** | цель не достигнута |
| Трекер: runtime | ≤ 10 МБ | **5.7 МБ working set / 1.0 МБ private** | под запущенной игрой |
| Трекер: CPU | ~0% | **0.0% за 2 с** | ожидание Job Object |
| Установщик | ≤ 20 МБ | **3.49 MiB** | NSIS, per-user |

UI полностью закрывается после запуска игры, поэтому 256 МБ WebView2 не
остаются на время игры; в фоне живёт только трекер.

## Ручная матрица

| Сценарий | Статус |
|---|---|
| NSIS per-user install | пройден; `%LOCALAPPDATA%\Antropic Launcher`, sidecar и uninstall.exe на месте |
| Онбординг, выбор корневой папки | пройден; скриншот `docs/verification/onboarding.png` |
| Скан библиотеки | пройден: 5 игр, `needs_choice` для неоднозначной папки, обложка импортирована |
| Обложка через asset protocol | пройден с реальным `%LOCALAPPDATA%`: красная обложка «ASHEN» видна в сетке и hero |
| Запуск, close-режим, автовозврат | пройден: UI закрылся, трекер 5.6–5.7 МБ, игра 3.6–3.7 МБ; после выхода UI вернулся на страницу игры |
| Запись сессий | пройдены сессии 5 с и 20 с, `exit_code=0`, статус `ended` |
| Keep-режим | пройден: окно осталось открытым, кнопка вернулась в «Играть», сессия 20 с записана |
| Missing + сохранение статистики | пройден: папка Ashen Vale убрана, статус `missing`, 3 сессии/45 с сохранены, game id не изменился |
| Relink после возврата папки | пройден: тот же game id, статус `installed`, 45 с сохранены |
| Смена корневой папки при удалённом старом пути | пройдена в Rust-тесте: game id и статистика сохраняются |
| Ошибка чтения одной папки | пройдена в Rust-тесте `apply_scan`: игра под сбойной папкой не становится `missing`, остальные проверяются |
| Недоступный корень | пройден: баннер «Скан завершён с ошибками», статусы не изменились |
| Неоднозначный exe | пройден: выбор exe, повторный скан сохраняет `installed` и ручной путь |
| Трекер не найден | пройден: окно не закрылось, показана ошибка с путём, сессия `failed` |
| Single instance | пройден: второй процесс завершился, foreground == главное окно |
| Длинный путь > 260 символов | пройден в Rust e2e: `test-game` запущен из длинного пути |
| Убийство трекера | пройден: игра продолжила работу, сессия закрылась как `interrupted` |
| Файлы игры не изменяются | пройден: SHA-256 всех файлов Ashen Vale до/после запуска совпали |
| Uninstall | пройден: каталог приложения удалён, `%LOCALAPPDATA%\AntropicLauncher` сохранён |
| Переустановка финального артефакта | пройдена; приложение оставлено на онбординге, тестовые данные убраны |

Скриншоты: `docs/verification/onboarding.png`, `library-final.png`,
`game-return.png`, `game-missing-live.png`, `root-unavailable.png`.

## Известные ограничения

- UI-память 255.9 МБ private выше цели 150 МБ; это стоимость WebView2, и UI
  закрывается на время игры.
- Установщик не подписан: SmartScreen может предупредить.
- Windows 10 не проверялась; целевая машина — Windows 11.
- Прокрутка 500 карточек не замерялась; скан 500 папок измерен.
- Изолированный запуск с подменённым `LOCALAPPDATA` не подходит для проверки
  обложек: Tauri `$LOCALDATA` резолвится через known folder, а не через
  переменную окружения. Обложка проверена с реальным `%LOCALAPPDATA%`.
- При смене корня, если старый путь ещё существует, скан может создать новые
  карточки; если старый путь удалён, fingerprint-relink сохраняет game id и
  статистику. Это осознанный компромисс против кражи статистики у ручного
  relink вне корня.
