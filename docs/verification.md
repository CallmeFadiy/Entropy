# Entropy — verification

Дата: 2026-11-15  
Ветка: `feat/antropic-launcher`  
Финальный установщик: `Entropy_0.1.0_x64-setup.exe`, 3 707 356 байт,
SHA-256 `78543AFA5D172077DB984E596B1B1B859865D577C96902A75955C4B6B2D6DEDB`.

## Автоматические тесты

| Проверка | Команда | Результат |
|---|---|---|
| Core: схема, сессии, отпечатки, миграция путей | `cargo test -p antropic-core` | 9 passed |
| Tracker: Job Object, heartbeat, журнал, UI | `cargo test -p antropic-tracker --features test-fixtures` | 11 passed (4 unit + 7 e2e) |
| Tracker: убийство трекера | `cargo test -p antropic-tracker --features test-fixtures --test recovery` | 1 passed |
| Launcher backend | `cargo test -p antropic-launcher` | 63 passed, 2 ignored (perf) |
| Perf: 500 папок | `cargo test -p antropic-launcher --release --test perf_scan -- --ignored --nocapture` | 2 passed |
| Frontend | `npm test` | 28 passed |
| Типы | `npm run typecheck` | pass |
| Сборка фронтенда | `npm run build` | pass |
| Rust-формат и clippy | `cargo fmt --check`, clippy core/tracker/launcher | pass |
| Полный прогон | `scripts/verify.ps1` | All verification steps passed |

Классификатор проверен отдельно на реальной папке с играми и приложениями:
приняты 2 игры (`Craft The World`, `Dragon Age: Инквизиция`), отклонены
7-Zip, Battle.net, Telegram Desktop, Microsoft Office, VS Code, Obsidian,
Handy, PMS и другие утилиты.

## Замеры

| Метрика | Цель | Факт | Условия |
|---|---|---|---|
| Скан 500 папок: discover + rank | ≤ 2 с | **180.7 мс** | release, 500 папок, hard links |
| Полный скан 500 папок: `run_scan` | ≤ 2 с | **557.1 мс** | release, PE-чтение, классификатор, БД |
| Холодный старт | ≤ 1.5 с | **427 мс** тёплый; **1 491 мс** первый после установки | release, `cold_start_ms` |
| UI: основной процесс | — | 5.7 МБ private / 29.4 МБ working set | release |
| UI: всё дерево WebView2 | ≤ 150 МБ | **219.2 МБ private / 399.2 МБ working set** | цель не достигнута |
| Трекер: runtime | ≤ 10 МБ | **7.1 МБ working set / ~1 МБ private** | под запущенной игрой |
| Трекер: CPU | ~0% | **0.0% за 2 с** | ожидание Job Object |
| Установщик | ≤ 20 МБ | **3.54 MiB** | NSIS, per-user |

UI полностью закрывается после запуска игры, поэтому WebView2 не остаётся на
время игры; в фоне живёт только трекер.

## Ручная матрица

| Сценарий | Статус |
|---|---|
| NSIS per-user install | пройден; `%LOCALAPPDATA%\Entropy`, sidecar и uninstall.exe на месте |
| Ярлыки и иконка | пройдены: `Entropy.lnk` на рабочем столе и в Start Menu, пиксельная `E` |
| Онбординг | пройден; футер «Офлайн / Без аккаунта / SQLite» удалён |
| Смешанная папка | пройдена: из 9 папок только 5 игровых; `Setup`, `_CommonRedist`, `Tool`, `Docs` пропущены |
| Обложка через asset protocol | пройдена: `Ashen Vale` показывает красную обложку из `%LOCALAPPDATA%\EntropyData\covers` |
| Установленные / отсутствующие | пройдено: 4 установленных белыми сверху, `Ashen Vale` серым в `MISSING` ниже |
| Автоскан | пройден при старте и после смены корня; кнопок ручного скана нет |
| Удаление «Избранного» и «Недавнего» | пройдено: разделов и звёзд в UI нет |
| Запуск, close-режим, автовозврат | пройден: UI закрылся, трекер 7.1 МБ, игра 3.7 МБ; после выхода UI вернулся |
| Запись сессий | пройдены сессии 3 с, `exit_code=0`, статус `ended` |
| Missing + сохранение статистики | пройден: папка убрана, статус `missing`, статистика сохраняется |
| Relink после возврата папки | пройден ранее в Rust-тестах и ручном сценарии |
| Неоднозначный exe | пройден: `needs_choice`, выбор exe, повторный скан сохраняет `installed` |
| Трекер не найден | пройден: окно не закрывается, ошибка с путём, сессия `failed` |
| Single instance | пройден: второй процесс завершается, окно получает фокус |
| Длинный путь > 260 символов | пройден в Rust e2e |
| Убийство трекера | пройден: игра продолжает работу, сессия `interrupted` |
| Миграция данных | пройдена: `%LOCALAPPDATA%\AntropicLauncher` → `%LOCALAPPDATA%\EntropyData`, пути обложек переписаны |
| Файлы игры не изменяются | пройдено ранее: SHA-256 файлов до/после запуска совпали |
| Uninstall | приложение удаляется, `%LOCALAPPDATA%\EntropyData` сохраняется |
| Чистая переустановка | пройдена: smoke-данные и `%TEMP%\antropic-smoke` удалены, приложение открылось на пустом онбординге |

Скриншоты: `docs/verification/onboarding.png`, `library-all.png`,
`library-final.png`, `game-final.png`, `settings.png`, `stats.png`.

## Известные ограничения

- Классификатор эвристический: редкая самодельная игра может не распознаться, а
  крупная утилита без известных метаданных — попасть в список. Списки и порог
  находятся в `src-tauri/src/scan/classify.rs`.
- Ручного добавления «это игра» пока нет: это осознанно отложено.
- UI-память 219.2 МБ private выше цели 150 МБ; это стоимость WebView2, UI
  закрывается на время игры.
- Установщик не подписан: SmartScreen может предупредить.
- Windows 10 не проверялась; целевая машина — Windows 11.
- Прокрутка 500 карточек не замерялась; скан 500 папок измерен.
