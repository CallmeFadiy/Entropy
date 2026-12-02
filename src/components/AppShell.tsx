import { AlertTriangle, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import { Outlet } from "react-router-dom";

import { api } from "../api/client";
import type { Settings } from "../api/types";
import { errorMessage } from "../lib/errors";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export interface AppShellContext {
  settings: Settings;
  onSettingsChange: (settings: Settings) => void;
}

export function AppShell({
  settings,
  onSettingsChange,
}: {
  settings: Settings;
  onSettingsChange: (settings: Settings) => void;
}) {
  const [scanError, setScanError] = useState<string | null>(null);
  const [retrying, setRetrying] = useState(false);
  const [consentBusy, setConsentBusy] = useState(false);
  const [consentError, setConsentError] = useState<string | null>(null);

  useEffect(() => {
    let stopError: (() => void) | undefined;
    let stopDone: (() => void) | undefined;
    void api.onScanError((message) => setScanError(message)).then((unlisten) => {
      stopError = unlisten;
    });
    void api.onScanDone(() => setScanError(null)).then((unlisten) => {
      stopDone = unlisten;
    });
    return () => {
      stopError?.();
      stopDone?.();
    };
  }, []);

  async function retry() {
    setRetrying(true);
    try {
      await api.scanLibrary();
    } catch (error) {
      setScanError(errorMessage(error));
    } finally {
      setRetrying(false);
    }
  }

  async function chooseConsent(value: boolean) {
    setConsentBusy(true);
    setConsentError(null);
    try {
      const saved = await api.setSettings({ downloadCovers: value });
      onSettingsChange(saved);
      if (value) {
        await api.refreshCovers().catch(() => undefined);
      }
    } catch (error) {
      setConsentError(errorMessage(error));
    } finally {
      setConsentBusy(false);
    }
  }

  return (
    <div className="app" data-testid="app">
      <Sidebar settings={settings} />
      <div className="app__main">
        <Topbar />
        {settings.rootPath && settings.downloadCovers === null ? (
          <div className="consent-banner" role="status">
            <div>
              <b>Скачивать обложки из Steam?</b>
              <span>
                Официальные постеры для игр. Только обложки, без аккаунта и
                телеметрии. Можно выключить в настройках.
              </span>
              {consentError ? (
                <span className="consent-banner__error">{consentError}</span>
              ) : null}
            </div>
            <div className="consent-banner__actions">
              <button
                className="btn btn--ghost"
                onClick={() => void chooseConsent(false)}
                disabled={consentBusy}
              >
                Не сейчас
              </button>
              <button
                className="btn btn--primary"
                onClick={() => void chooseConsent(true)}
                disabled={consentBusy}
              >
                Включить
              </button>
            </div>
          </div>
        ) : null}
        {scanError ? (
          <div className="root-banner" role="status">
            <AlertTriangle size={16} />
            <div>
              <b>Скан завершён с ошибками.</b> Часть папок не проверена, их
              статусы не менялись.
              <span className="root-banner__detail">{scanError}</span>
            </div>
            <button
              className="btn btn--ghost"
              onClick={() => void retry()}
              disabled={retrying}
            >
              <RefreshCw size={14} className={retrying ? "spin" : undefined} />
              Повторить
            </button>
          </div>
        ) : null}
        <main className="content">
          <Outlet context={{ settings, onSettingsChange }} />
        </main>
      </div>
    </div>
  );
}
