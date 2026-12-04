# Entropy Android

Отдельное Android-приложение: библиотека игр, установленных на телефоне, запуск
через системный `Intent` и локальная статистика. Не companion-версия Windows и не
веб-обёртка — нативное приложение на Kotlin и Jetpack Compose.

![Библиотека](../docs/verification/android-phone-covers.png)

## Что делает

- Находит установленные приложения с категорией `GAME` (или флагом
  `FLAG_IS_GAME`), у которых есть activity запуска.
- Показывает установленные игры сверху светлым, пропавшие — ниже серым.
  Пропавшая игра сохраняет статистику и возвращается в список, если установить её
  снова.
- Рисует иконку игры на всей карточке 3:4: `ContentScale.Crop` и зум 8 %, чтобы
  убрать белую рамку исходной иконки. У пропавших игр картинка серая.
- Скрывает игру со страницы игры. Настройка «Показать скрытые игры» добавляет в
  библиотеку отдельную категорию «Скрытые»; статистика скрытой игры сохраняется.
- Запускает игру через `PackageManager.getLaunchIntentForPackage`; сторонние
  оболочки и ярлыки не нужны.
- Считает время через `UsageStatsManager`, если выдано разрешение **Usage
  Access**. Без разрешения библиотека и запуск работают, время не пишется.
- Хранит всё локально: SQLite, SharedPreferences и PNG-иконки в кэше обложек.

## Стек

| Компонент | Версия |
|---|---|
| Gradle | 8.13 |
| Android Gradle Plugin | 8.13.2 |
| Kotlin | 2.2.21 |
| Compose BOM | 2025.10.01 |
| compileSdk / targetSdk | 36 |
| minSdk | 26 |
| JDK | 21 |

## Сборка

Нужны Android SDK (platform 36, build-tools 36), JDK 21 и эмулятор или
устройство. На этой машине SDK лежит в `%LOCALAPPDATA%\Android\Sdk`, JDK —
в `C:\Program Files\Microsoft\jdk-21.0.13.21-hotspot`.

```powershell
cd android
$env:JAVA_HOME = 'C:\Program Files\Microsoft\jdk-21.0.13.21-hotspot'
.\gradlew.bat testDebugUnitTest assembleDebug
```

APK: `android/app/build/outputs/apk/debug/app-debug.apk`.

Launcher-иконка и `PixelMark` в шапке — **D · Collapse** (четыре угла сходятся к
пикселю): градиент Iris на тёмной плитке, PNG в `mipmap-mdpi`…`mipmap-xxxhdpi`.

Установка на запущенный эмулятор:

```powershell
adb install -r app\build\outputs\apk\debug\app-debug.apk
adb shell am start -n com.antropic.entropy/.MainActivity
```

`local.properties` и каталоги `build/` не коммитятся.

## Разрешения

| Разрешение | Зачем |
|---|---|
| `QUERY_ALL_PACKAGES` | видеть все установленные приложения и их иконки |
| `PACKAGE_USAGE_STATS` | читать события использования для времени в играх |

`PACKAGE_USAGE_STATS` — особое разрешение: его нельзя выдать диалогом. Экран
«Разрешите статистику» открывает системные настройки. На эмуляторе для
автотестов:

```powershell
adb shell appops set com.antropic.entropy GET_USAGE_STATS allow
```

## Как считается время

`UsageTracker` читает `UsageEvents` за окно до 7 дней (не чаще одного раза на
границе запуска) и передаёт их в `UsageSessionBuilder`:

- `MOVE_TO_FOREGROUND` открывает сессию, `MOVE_TO_BACKGROUND` закрывает;
- сессии короче 5 секунд игнорируются;
- пакеты вне библиотеки игнорируются;
- повторный `MOVE_TO_FOREGROUND` не сбрасывает начало;
- уникальный индекс `(package_name, started_at)` не даёт записать сессию дважды.

Перед запуском игры граница синхронизации сдвигается, а при возврате в Entropy
сессии дочитываются. Поэтому время засчитывается и тогда, когда игра
запускается не из Entropy.

## Данные

```
/data/data/com.antropic.entropy/
  databases/entropy.db      игры, сессии, агрегаты
  files/covers/*.png        иконки приложений, сохранённые как обложки
  shared_prefs/entropy.xml  онбординг, граница синхронизации
```

Скан не удаляет строки: при исчезновении пакета `installed = 0`, статистика и
сессии остаются.

## Экраны

- Онбординг: «Найти игры», опциональный переход к разрешению статистики.
- Библиотека: две колонки 3:4, группы «Установлены» и «Не найдены», поиск,
  сортировка (название, последний запуск, время, дата добавления).
- Игра: обложка, версия, статистика, последние сессии, «Играть», настройки
  приложения; для пропавшей игры кнопка запуска отключена.
- Статистика: суммарное время, число игр и сессий, среднее, топ по времени,
  последние сессии.
- Настройки: повторный поиск, «Показать скрытые игры», состояние Usage Access,
  «О программе».

Аппаратная кнопка «Назад» возвращает из поиска, страницы игры и разрешения, а
также из вкладок статистики и настроек — в библиотеку.

## Тестовые игры

Модуль `samplegame` собирает пять маленьких APK с категорией `game`, чтобы
проверять скан, запуск и статистику на чистом эмуляторе:

```powershell
.\gradlew.bat :samplegame:assembleOneDebug :samplegame:assembleTwoDebug `
  :samplegame:assembleThreeDebug :samplegame:assembleFourDebug `
  :samplegame:assembleFiveDebug
```

Пакеты: `com.entropic.sample.one` … `.five`. Названия: Asphalt 9, Stardew
Valley, Dead Cells, Vampire Survivors, Genshin Impact. Это не настоящие игры, а
заглушки с одной activity.

## Проверка на устройстве

```powershell
adb install -r app\build\outputs\apk\debug\app-debug.apk
adb install -r app\build\outputs\apk\androidTest\debug\app-debug-androidTest.apk
adb shell am instrument -w `
  -e class com.antropic.entropy.DeviceSmokeTest `
  com.antropic.entropy.test/androidx.test.runner.AndroidJUnitRunner
```

Тест пишет в logcat (тег `EntropySmoke`) число найденных игр, наличие intent
запуска у каждой и состояние Usage Access.

На MIUI без «USB-отладки (безопасность)» заблокирован `adb shell input`, а
instrumentation не может поднять Activity из фона («Abort background activity
starts»). С включённой настройкой кнопки можно нажимать через adb и проверять
запуск игры на телефоне. Без неё UI проверяется на эмуляторе, а на устройстве —
установка, сканер, intent запуска и статистика. Единственная настройка, которая
нужна для статистики, — Usage Access; её можно выдать вручную в настройках
Android.

## Ограничения

- В библиотеку попадают только приложения, которые сами сообщают категорию
  `GAME`. Эмуляторы и игры без activity запуска не находятся.
- Расширенный режим `QUERY_ALL_PACKAGES` может не подойти для публикации в Google
  Play; для личной сборки ограничений нет.
- Без Usage Access время не пишется; автоматически выдать разрешение нельзя.
- Сессия закрывается событием `MOVE_TO_BACKGROUND`. Если процесс игры убит
  системой без такого события, последняя сессия может не записаться.
- Нет ручного скрытия игр и экспорта, хотя места под них в макете были.
- Debug-сборка не подписана release-ключом; для установки на устройство нужен
  `adb` или разрешение на установку из неизвестных источников.
