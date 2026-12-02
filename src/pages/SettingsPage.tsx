import {
  Archive,
  FolderOpen,
  HardDrive,
  RefreshCw,
  ScrollText,
} from "lucide-react";
import { useEffect, useState } from "react";
import { useOutletContext } from "react-router-dom";

import { api } from "../api/client";
import type { Settings } from "../api/types";
import type { AppShellContext } from "../components/AppShell";
import { Button } from "../components/Button";
import { useCoversStatus } from "../hooks/useCoversStatus";
import { useToasts } from "../hooks/useToasts";
import { errorMessage } from "../lib/errors";

export function SettingsPage() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [sgdbKey, setSgdbKey] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const { running: coversRunning, progress: coversProgress } = useCoversStatus();
  const { push } = useToasts();
  const shell = useOutletContext<AppShellContext | null>();

  useEffect(() => {
    let alive = true;
    void api
      .getSettings()
      .then((loaded) => {
        if (alive) {
          setSettings(loaded);
          setSgdbKey(loaded.steamgriddbApiKey ?? "");
        }
      })
      .catch((err) => {
        if (alive) setError(errorMessage(err));
      });
    return () => {
      alive = false;
    };
  }, []);

  async function save(patch: Parameters<typeof api.setSettings>[0]) {
    setBusy(true);
    try {
      const updated = await api.setSettings(patch);
      setSettings(updated);
      shell?.onSettingsChange(updated);
      setError(null);
      return true;
    } catch (err) {
      setError(errorMessage(err));
      push("error", errorMessage(err));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function pickRoot() {
    const root = await api.pickRootFolder();
    if (!root) return;
    await save({ rootPath: root });
    try {
      await api.scanLibrary();
      push("info", "Индексация запущена");
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function refreshCovers() {
    try {
      await api.refreshCovers();
      push("info", "Обновление обложек запущено");
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function backup() {
    setBusy(true);
    try {
      const path = await api.makeBackup();
      push("success", `Копия создана: ${path.split(/[\\/]/).pop()}`);
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  if (!settings) {
    return (
      <div className="game-loading">
        {error ? <span className="form-error">{error}</span> : "Загружаю настройки…"}
      </div>
    );
  }

  return (
    <section className="settings-page" data-testid="settings">
      <div className="page-title">
        <h2>Настройки</h2>
        <p>Всё локально. Аккаунта, облака и телеметрии нет.</p>
      </div>

      <section className="panel settings-section">
        <h3>Библиотека</h3>
        <div className="setting-row">
          <div>
            <div className="setting-label">Корневая папка</div>
            <div className="setting-value mono">{settings.rootPath ?? "не выбрана"}</div>
          </div>
          <div className="setting-actions">
            <Button variant="ghost" onClick={() => void pickRoot()} disabled={busy}>
              <FolderOpen size={15} />
              Выбрать папку
            </Button>
          </div>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">После запуска игры</div>
            <div className="setting-hint">
              Лаунчер закроется или останется открытым.
            </div>
          </div>
          <div className="radio-group">
            <label className="radio">
              <input
                type="radio"
                name="after-launch"
                checked={settings.afterLaunch === "close"}
                onChange={() => void save({ afterLaunch: "close" })}
              />
              Закрыть лаунчер
            </label>
            <label className="radio">
              <input
                type="radio"
                name="after-launch"
                checked={settings.afterLaunch === "keep"}
                onChange={() => void save({ afterLaunch: "keep" })}
              />
              Оставить открытым
            </label>
          </div>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">Возвращаться после игры</div>
            <div className="setting-hint">
              Открыть страницу игры, когда процесс завершится.
            </div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              checked={settings.returnAfterGame}
              onChange={(event) =>
                void save({ returnAfterGame: event.target.checked })
              }
            />
            <span />
          </label>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">Показать скрытые игры</div>
            <div className="setting-hint">
              В библиотеке появится категория «Скрытые». Скрыть игру можно только
              на её странице.
            </div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              aria-label="Показать скрытые игры"
              checked={settings.showHidden}
              onChange={(event) =>
                void save({ showHidden: event.target.checked })
              }
            />
            <span />
          </label>
        </div>
      </section>

      <section className="panel settings-section">
        <h3>Обложки</h3>
        <div className="setting-row">
          <div>
            <div className="setting-label">Скачивать обложки из Steam</div>
            <div className="setting-hint">
              Официальные постеры. Запросы идут только к
              store.steampowered.com и cdn.cloudflare.steamstatic.com, без
              аккаунта и телеметрии.
            </div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              aria-label="Скачивать обложки из Steam"
              checked={settings.downloadCovers === true}
              onChange={(event) => {
                const value = event.target.checked;
                void save({ downloadCovers: value }).then((saved) => {
                  if (saved && value) void refreshCovers();
                });
              }}
            />
            <span />
          </label>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">SteamGridDB</div>
            <div className="setting-hint">
              Постер 3:4, фон 16:9 и логотип. Запросы идут только к
              steamgriddb.com и его CDN. Нужен бесплатный API-ключ.
            </div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              aria-label="SteamGridDB"
              checked={settings.steamgriddbEnabled}
              onChange={(event) => {
                const value = event.target.checked;
                void save({ steamgriddbEnabled: value }).then((saved) => {
                  if (saved && value) void refreshCovers();
                });
              }}
            />
            <span />
          </label>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">API-ключ SteamGridDB</div>
            <div className="setting-hint">
              Ключ хранится локально. Получить можно в профиле SteamGridDB →
              API.
            </div>
          </div>
          <div className="setting-actions sgdb-key">
            <input
              aria-label="API-ключ SteamGridDB"
              value={sgdbKey}
              onChange={(event) => setSgdbKey(event.target.value)}
              placeholder="вставьте ключ"
              spellCheck={false}
            />
            <Button
              variant="ghost"
              onClick={() =>
                void save({ steamgriddbApiKey: sgdbKey }).then((saved) => {
                  if (saved) push("success", "Ключ SteamGridDB сохранён");
                })
              }
              disabled={busy}
            >
              Сохранить
            </Button>
          </div>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">Обновить обложки</div>
            <div className="setting-hint">
              Повторно пройти цепочку источников, включая локальный арт и
              артбуки. Ручные обложки не меняются.
            </div>
          </div>
          <div className="setting-actions">
            {coversRunning ? (
              <span className="scan-state" aria-live="polite">
                {coversProgress?.total
                  ? `ОБЛОЖКИ ${coversProgress.done}/${coversProgress.total}`
                  : "ОБЛОЖКИ…"}
              </span>
            ) : null}
            <Button
              variant="ghost"
              onClick={() => void refreshCovers()}
              disabled={busy || coversRunning}
            >
              <RefreshCw size={15} />
              Обновить все обложки
            </Button>
          </div>
        </div>
      </section>

      <section className="panel settings-section">
        <h3>Данные</h3>
        <div className="setting-row">
          <div>
            <div className="setting-label">Папка данных</div>
            <div className="setting-value mono">{settings.dataDir}</div>
          </div>
          <div className="setting-actions">
            <Button variant="ghost" onClick={() => void api.openDataFolder()}>
              <HardDrive size={15} />
              Открыть
            </Button>
          </div>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">Резервная копия</div>
            <div className="setting-hint">
              SQLite-копия базы. Хранятся последние пять.
            </div>
          </div>
          <Button variant="ghost" onClick={() => void backup()} disabled={busy}>
            <Archive size={15} />
            Сделать копию
          </Button>
        </div>
        <div className="setting-row">
          <div>
            <div className="setting-label">Логи</div>
            <div className="setting-hint">Диагностика лаунчера и трекера.</div>
          </div>
          <Button variant="ghost" onClick={() => void api.openLogs()}>
            <ScrollText size={15} />
            Открыть логи
          </Button>
        </div>
      </section>

      <section className="panel settings-section">
        <h3>О программе</h3>
        <div className="setting-row">
          <div>
            <div className="setting-label">Entropy</div>
            <div className="setting-hint">Версия {settings.appVersion}</div>
          </div>
          <span className="badge">Windows · офлайн</span>
        </div>
      </section>

      {error ? <div className="form-error">{error}</div> : null}
    </section>
  );
}
