# Installer 0.1.0 — Entropy

Собран из ветки `feat/antropic-launcher` командой `npm run tauri build`.
Артефакт включает классификатор игр, Terminal/Iris-интерфейс, миграцию данных и
удаление «Избранного», «Недавнего» и ручного скана.

## Артефакты

| Файл | Размер |
|---|---|
| `Entropy_0.1.0_x64-setup.exe` | 3 707 356 байт (3.54 MiB) |
| `antropic-launcher.exe` | 13 086 208 байт |
| `antropic-tracker.exe` | 2 352 128 байт |

SHA-256 установщика:

```
78543AFA5D172077DB984E596B1B1B859865D577C96902A75955C4B6B2D6DEDB
```

Установщик: NSIS, per-user, `downloadBootstrapper` для WebView2. Sidecar
`antropic-tracker` включён через `bundle.externalBin`. Ярлыки `Entropy.lnk`
создаются на рабочем столе и в Start Menu; иконка — пиксельная `E` из
`assets/entropy-icon.svg`.

## Замеры release-сборки

| Метрика | Цель | Факт | Комментарий |
|---|---|---|---|
| Установщик | ≤ 20 МБ | **3.54 MiB** | pass |
| Холодный старт (тёплый кэш) | ≤ 1.5 с | **427 мс** | `cold_start_ms` |
| Холодный старт (первый после установки) | ≤ 1.5 с | **1 491 мс** | `cold_start_ms`, pass |
| UI: основной процесс | — | 5.7 МБ private / 29.4 МБ working set | без WebView2 |
| UI: всё дерево WebView2 | ≤ 150 МБ | **219.2 МБ private / 399.2 МБ working set** | цель не достигнута |
| Трекер: runtime | ≤ 10 МБ | **7.1 МБ working set / ~1 МБ private** | под запущенной игрой |
| Трекер: CPU | ~0% | **0.0% за 2 с** | ожидание Job Object |
| Скан 500 папок (discover + rank) | ≤ 2 с | **180.7 мс** | release |
| Полный скан 500 папок (`run_scan`) | ≤ 2 с | **557.1 мс** | release, классификатор, без обложек |

## Проверено

- Установка `/S` в `%LOCALAPPDATA%\Entropy`; sidecar, uninstall.exe и ярлыки
  на месте.
- Иконка Entropy в окне, установщике и ярлыках.
- Онбординг без футера «Офлайн / Без аккаунта / SQLite».
- Смешанная папка: из 9 подпапок проиндексированы только 5 игровых; установщик,
  redist, утилита и docs пропущены.
- Классификатор на реальной папке с приложениями: приняты только игры,
  отклонены 7-Zip, Battle.net, Telegram, Office, VS Code, Obsidian, Handy, PMS.
- Обложка через asset protocol, установленные сверху белым, отсутствующие
  серым.
- Автоскан при старте и смене корня; кнопок ручного скана нет.
- Close-режим и автовозврат, сессия 3 с с `exit_code=0`.
- Миграция `%LOCALAPPDATA%\AntropicLauncher` → `%LOCALAPPDATA%\EntropyData`.
- Uninstall удаляет файлы приложения, `%LOCALAPPDATA%\EntropyData` сохраняется.
- SHA-256 файлов игры до/после запуска совпадают.

## Не проверено

- SmartScreen/подпись: установщик не подписан.
- Windows 10: целевая машина — Windows 11.
- Прокрутка 500 карточек: не замерялась.
- UI-память 219.2 МБ private выше цели 150 МБ; это ограничение WebView2, UI
  закрывается на время игры.
- Ручное добавление «это игра» отсутствует по дизайну.

## Toolchain

Visual Studio Build Tools 2022 17.14.45, MSVC 14.44 (`link.exe`), Windows SDK
10.0.26100. Полный `scripts/verify.ps1` проходит.
