# Entropy Android — проверка

Дата: 2026-11-16  
Ветка: `feat/antropic-launcher`  
Устройство: эмулятор `Medium_Phone_API_37.0`, Android 17 (API 37),
1080×2400, 420 dpi (x86_64, Google Play).

## Артефакт

| Файл | Размер | SHA-256 |
|---|---|---|
| `android/app/build/outputs/apk/debug/app-debug.apk` | 11 487 902 байта | `F213CF7657E7E62E9540AC16750269CCAE5E776A3C5A7E09515963E67F6FC104` |

Сборка: Gradle 8.13, AGP 8.13.2, Kotlin 2.2.21, Compose BOM 2025.10.01,
compileSdk 36, minSdk 26, JDK 21 (`C:\Program Files\Microsoft\jdk-21.0.13.21-hotspot`).

```powershell
cd android
$env:JAVA_HOME = 'C:\Program Files\Microsoft\jdk-21.0.13.21-hotspot'
.\gradlew.bat testDebugUnitTest assembleDebug
```

## Автоматические тесты

| Набор | Результат |
|---|---|
| `GameSortTest` | 3 passed |
| `UsageSessionBuilderTest` | 5 passed |
| **Итого** | **8 passed, 0 failed** |

Покрыто: сортировка по названию без учёта регистра, по времени и по последнему
запуску; сборка сессии по событиям, минимальная длительность 5 с, неизвестные
пакеты, параллельные игры, повторный foreground.

## Ручная матрица

| Сценарий | Результат |
|---|---|
| Первый запуск | Онбординг «Игры на телефоне», кнопка «Найти игры» |
| Скан установленных игр | Найдены 5 тестовых APK с названиями, версиями и иконками |
| Библиотека | Две колонки 3:4, установленные сверху, счётчик «5 установлено · 0 не найдено» |
| Поиск | Поле получает фокус, ввод «dead» оставляет только Dead Cells |
| Сортировка | Bottom sheet с четырьмя порядками; выбор применяется |
| Запуск игры | `topResumedActivity=com.entropic.sample.one/SampleGameActivity` |
| Usage Access | `appops GET_USAGE_STATS: allow`; после возврата записана сессия 35 с |
| Повторный запуск | Ещё одна сессия 13 с; итог 48 с и 2 сессии, дублей нет |
| Статистика | Всего 35 сек, 1 сессия, среднее 35 сек, топ и последняя сессия |
| Пропавшая игра | После `adb uninstall com.entropic.sample.one` — группа «Не найдены», серая карточка, «35 сек · сегодня» сохранены |
| Возврат игры | После повторной установки и перезапуска игра снова в «Установлены», статистика на месте |
| Карточка пропавшей игры | Кнопка «Игра не установлена» отключена, текст объясняет, что статистика сохранена |
| Кнопка «Назад» | Из поиска (после закрытия клавиатуры), игры и разрешения возвращает в библиотеку, не закрывает приложение |
| Тёмная тема | Iris/Terminal+, крупная типографика, нижние вкладки |

## Скриншоты

| Файл | Что показывает |
|---|---|
| `docs/verification/android-onboarding.png` | Онбординг и поиск игр |
| `docs/verification/android-library.png` | Библиотека после возврата игры, 5 установлено |
| `docs/verification/android-game.png` | Страница игры после сессии 35 с |
| `docs/verification/android-stats.png` | Статистика: 35 сек, 1 сессия, топ |
| `docs/verification/android-missing.png` | Пропавшая игра в серой группе с сохранённой статистикой |
| `docs/verification/android-phone-library.png` | Xiaomi 21121210G: 18 реальных игр, Usage Access включён |

## Проверка на физическом устройстве

Устройство: Xiaomi 21121210G, Android 13 (API 33), arm64-v8a, 1080×2400,
440/450 dpi.

| Сценарий | Результат |
|---|---|
| Установка | `adb install -r app-debug.apk` — Success |
| Usage Access | был выключен; с согласия пользователя выдан `appops GET_USAGE_STATS allow` |
| Сканер | найдено 18 установленных игр, у всех `getLaunchIntentForPackage != null` |
| Библиотека | 18 карточек с реальными иконками и названиями, без тестовых записей |
| История использования | 237 сессий из UsageEvents за 7 дней; топ: Vengeance, Auto Drill, ExoMiner |
| Новая сессия | тестовая игра запущена, возврат в Entropy: 16 с, 1 сессия |
| Пропавшая игра | после удаления тестовой игры `installed=0`, 16 с и сессия сохранены |
| Очистка | тестовая игра и её сессия удалены из БД; осталось 18 игр и 236 сессий |

Скриншот: `docs/verification/android-phone-library.png`.

Особенность MIUI: `adb shell input` и запуск Activity из instrumentation
блокируются («Abort background activity starts»). Поэтому кнопки на телефоне
не нажимались через adb: UI проверялся на эмуляторе, а на устройстве —
установка, сканер, intent запуска, Usage Access, запись сессии и missing.

Проверка данных без UI:

```powershell
adb shell am instrument -w `
  -e class com.antropic.entropy.DeviceSmokeTest `
  com.antropic.entropy.test/androidx.test.runner.AndroidJUnitRunner
```

## Замечания

- Debug APK содержит отладочные символы Compose; release-сборка не выпускалась.
- Время проверялось на заглушках `samplegame`, а не на реальных играх из Google
  Play: для проверки важны `PackageManager`, `Intent` и `UsageEvents`, а не
  содержимое игры.
- Сессия 35 с включает время от нажатия «Играть» до возврата в Entropy; это
  ожидаемое поведение границы синхронизации.
- `QUERY_ALL_PACKAGES` подходит для личной сборки, но требует обоснования при
  публикации в Google Play.
