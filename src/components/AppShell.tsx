import { AlertTriangle, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import { Outlet } from "react-router-dom";

import { api } from "../api/client";
import type { Settings } from "../api/types";
import { errorMessage } from "../lib/errors";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export function AppShell({ settings }: { settings: Settings }) {
  const [scanError, setScanError] = useState<string | null>(null);
  const [retrying, setRetrying] = useState(false);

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

  return (
    <div className="app" data-testid="app">
      <Sidebar settings={settings} />
      <div className="app__main">
        <Topbar />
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
          <Outlet />
        </main>
      </div>
    </div>
  );
}
