# Entropy Android — проверка

Дата: 2026-11-16  
Ветка: `feat/antropic-launcher`  
Устройство: эмулятор `Medium_Phone_API_37.0`, Android 17 (API 37),
1080×2400, 420 dpi (x86_64, Google Play).

## Артефакт

| Файл | Размер | SHA-256 |
|---|---|---|
| `android/app/build/outputs/apk/debug/app-debug.apk` | 11 629 845 байт | `3EC1C554A2233ADCC44D490232D2D2723760EABD5BC2EA94A327078609329541` |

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
| `docs/verification/android-phone-covers.png` | Актуальные обложки: игра растянута на всю карточку |
| `docs/verification/android-phone-cover-game.png` | Страница Arrow Quest: 19 с, 2 сессии, список сессий |

Скриншоты библиотеки и игры на эмуляторе (`android-library.png`,
`android-game.png`, `android-missing.png`) сделаны до перехода на обложки во всю
карточку; актуальный вид — `android-phone-covers.png` и
`android-phone-cover-game.png`.

## Проверка на физическом устройстве

Устройство: Xiaomi 21121210G, Android 13 (API 33), arm64-v8a, 1080×2400,
440/450 dpi.

| Сценарий | Результат |
|---|---|
| Установка | `adb install -r app-debug.apk` — Success |
| Usage Access | был выключен; с согласия пользователя выдан `appops GET_USAGE_STATS allow` |
| Сканер | найдено 18 установленных игр, у всех `getLaunchIntentForPackage != null` |
| Библиотека | 18 карточек с реальными иконками и названиями, без тестовых записей |
| Обложки | иконка игры заполняет всю карточку 3:4 (`ContentScale.Crop` + зум 8 %, чтобы убрать белую рамку исходной иконки) |
| История использования | 237 сессий из UsageEvents за 7 дней; топ: Vengeance, Auto Drill, ExoMiner |
| Кнопка «Играть» | Arrow Quest запущена через Intent, `topResumedActivity=com.Wispwood.ArrowQuest/UnityPlayerActivity` |
| Новая сессия | после возврата: 11 с, 1 сессия; повторный запуск: 8 с, итог 19 с и 2 сессии |
| Список сессий | исправлена гонка: после возврата показываются обе сессии, а не пустой список |
| Тестовая игра | после удаления `com.entropic.sample.one`: `installed=0`, 16 с и сессия сохранены, затем запись удалена |
| Итог | 18 реальных игр, 238 сессий; тестовых записей и тестовых APK нет |

Скриншоты: `docs/verification/android-phone-covers.png`,
`docs/verification/android-phone-cover-game.png`.

Особенность MIUI: без «USB-отладки (безопасность)» `adb shell input` и запуск
Activity из instrumentation блокируются («Abort background activity starts»).
После включения этой настройки пользователем кнопки на телефоне проверены через
adb. Если настройка выключена, остаются только data-проверки без UI.

Проверка данных без UI:

```powershell
adb shell am instrument -w `
  -e class com.antropic.entropy.DeviceSmokeTest `
  com.antropic.entropy.test/androidx.test.runner.AndroidJUnitRunner
```

Разрешения: Usage Access оставлен включённым — без него не работает статистика.
Тестовый APK `com.antropic.entropy.test` удалён после проверки. «USB-отладку
(безопасность)» не выключал: это настройка устройства, её можно отключить вручную.

## Замечания

- Debug APK содержит отладочные символы Compose; release-сборка не выпускалась.
- Время проверялось и на заглушках `samplegame`, и на реальной Arrow Quest:
  важны `PackageManager`, `Intent` и `UsageEvents`, а не содержимое игры.
- Сессия включает время от нажатия «Играть» до возврата в Entropy; это
  ожидаемое поведение границы синхронизации.
- `QUERY_ALL_PACKAGES` подходит для личной сборки, но требует обоснования при
  публикации в Google Play.
