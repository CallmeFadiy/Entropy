# Entropy — verification

Дата: 2026-11-15  
Ветка: `feat/antropic-launcher`  
Финальный установщик: `Entropy_0.1.0_x64-setup.exe`, 4 496 743 байт (4.29 MiB),
SHA-256 `E20E178976EB425496888574CF4C409964707DF2BD1EACC98D245C4198AE7B36`.

## Автоматические тесты

| Проверка | Команда | Результат |
|---|---|---|
| Core: схема, сессии, отпечатки, миграция путей | `cargo test -p antropic-core` | 9 passed |
| Tracker: Job Object, heartbeat, журнал, UI | `cargo test -p antropic-tracker --features test-fixtures` | 11 passed (4 unit + 7 e2e) |
| Tracker: убийство трекера | `cargo test -p antropic-tracker --features test-fixtures --test recovery` | 1 passed |
| Launcher backend | `cargo test -p antropic-launcher` | 119 passed, 2 ignored (perf) |
| Perf: 500 папок | `cargo test -p antropic-launcher --release --test perf_scan -- --ignored --nocapture` | 2 passed |
| Frontend | `npm test` | 41 passed |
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
| Скан 500 папок: discover + rank | ≤ 2 с | **180.6 мс** | release, 500 папок, hard links |
| Полный скан 500 папок: `run_scan` | ≤ 2 с | **591.3 мс** | release, PE-чтение, классификатор, БД |
| Холодный старт | ≤ 1.5 с | **750 мс** тёплый | release, `cold_start_ms`; первый после установки отдельно не замерялся |
| UI: основной процесс | — | 8.0 МБ private / 34.0 МБ working set | release |
| UI: всё дерево WebView2 | ≤ 150 МБ | не перемерялось после обложек; ранее 219.2 МБ private | цель не достигнута |
| Трекер: runtime | ≤ 10 МБ | **7.1 МБ working set / ~1 МБ private** | под запущенной игрой |
| Трекер: CPU | ~0% | **0.0% за 2 с** | ожидание Job Object |
| Установщик | ≤ 20 МБ | **4.29 MiB** | NSIS, per-user |

UI полностью закрывается после запуска игры, поэтому WebView2 не остаётся на
время игры; в фоне живёт только трекер.

## Ручная матрица

| Сценарий | Статус |
|---|---|
| NSIS per-user install | пройден; `%LOCALAPPDATA%\Entropy`, sidecar и uninstall.exe на месте |
| Ярлыки и иконка | пройдены: `Entropy.lnk` на рабочем столе и в Start Menu, пиксельная `E` |
| Онбординг | пройден; футер «Офлайн / Без аккаунта / SQLite» удалён |
| Смешанная папка | пройдена: из 11 папок проиндексированы 7 игровых; `Setup`, `_CommonRedist`, `Tool`, `Docs` пропущены |
| Обложка через asset protocol | пройдена: `Ashen Vale` показывает локальную обложку из `%LOCALAPPDATA%\EntropyData\covers` |
| Steam CDN обложка | пройдена: `Craft The World` (appid 248390) получил официальный портрет 600×800, `meta.json` → `steam_cdn` |
| Артбук CBZ | пройден: `Artbook Game/Artbook.cbz` дал обложку 600×800, `meta.json` → `artbook` |
| Согласие на сеть | пройдено: чекбокс в онбординге и одноразовый баннер; при отказе запросов нет |
| Переключатель обложек | пройден: сохранение `downloadCovers`, кнопка «Обновить все обложки», прогресс в topbar |
| Источник обложки | пройден: страница `Craft The World` показывает `Обложка: Steam`, кнопка «Обновить обложку» |
| Ручная обложка | пройдена в Rust-тестах: `manual_fields = ["cover"]` не перезаписывается |
| Офлайн-режим | пройден в Rust-тестах: при `allow_network = false` HTTP не вызывается |
| Установленные / отсутствующие | пройдено: установленные белыми сверху, отсутствующие серым `MISSING` ниже |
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
`library-final.png`, `game-final.png`, `settings.png`, `stats.png`,
`cover-onboarding.png`, `cover-settings.png`, `cover-library.png`,
`cover-game.png`.

Сетевые запросы обложек ограничены `store.steampowered.com`,
`cdn.cloudflare.steamstatic.com` и `shared.cloudflare.steamstatic.com`.
Аккаунт, API-ключ, cookies и телеметрия не используются; изображения
кэшируются локально.

## Известные ограничения

- Классификатор эвристический: редкая самодельная игра может не распознаться, а
  крупная утилита без известных метаданных — попасть в список. Списки и порог
  находятся в `src-tauri/src/scan/classify.rs`.
- Обложки эвристические: нечёткое название может не найтись, PDF-артбук без
  растровых страниц не извлечётся, CBR/RAR не поддерживается. Ручная замена
  файлом всегда доступна.
- Steam CDN и Store — внешние сервисы; при смене URL остаётся локальный арт или
  заглушка.
- Ручного добавления «это игра» пока нет: это осознанно отложено.
- UI-память после обложек не перемерялась; ранее дерево WebView2 занимало
  219.2 МБ private, выше цели 150 МБ. UI закрывается на время игры.
- Установщик не подписан: SmartScreen может предупредить.
- Windows 10 не проверялась; целевая машина — Windows 11.
- Прокрутка 500 карточек не замерялась; скан 500 папок измерен.
