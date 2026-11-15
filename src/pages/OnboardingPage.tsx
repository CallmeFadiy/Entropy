import { useState } from "react";

import { api } from "../api/client";
import type { Settings } from "../api/types";
import { BrandMark } from "../components/BrandMark";
import { errorMessage } from "../lib/errors";
import { Button } from "../components/Button";

interface OnboardingPageProps {
  onComplete: (settings: Settings) => void;
}

export function OnboardingPage({ onComplete }: OnboardingPageProps) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [downloadCovers, setDownloadCovers] = useState(true);

  async function choose() {
    setError(null);
    const root = await api.pickRootFolder();
    if (!root) return;
    setBusy(true);
    try {
      const settings = await api.setSettings({ rootPath: root, downloadCovers });
      await api.scanLibrary();
      onComplete(settings);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="onboarding" data-testid="onboarding">
      <div className="onboarding__glow" />
      <div className="onboarding__card">
        <div className="brand brand--large">
          <BrandMark />
          <div className="brand__name">
            ENTROPY<span>LOCAL LIBRARY</span>
          </div>
        </div>
        <p className="onboarding__kicker">Локальная библиотека</p>
        <h1>Выберите папку с играми</h1>
        <p className="onboarding__text">
          Entropy не копирует и не изменяет игры. Она сама найдёт игры в папке и
          пропустит установщики и служебные файлы. Данные и статистика хранятся
          только на этом компьютере.
        </p>
        {error ? <div className="form-error">{error}</div> : null}
        <label className="onboarding__consent">
          <input
            type="checkbox"
            checked={downloadCovers}
            onChange={(event) => setDownloadCovers(event.target.checked)}
          />
          <span>
            <b>Скачивать обложки из Steam</b>
            <small>
              Официальные постеры. Только обложки, без аккаунта. Можно выключить
              в настройках.
            </small>
          </span>
        </label>
        <div className="onboarding__actions">
          <Button variant="primary" onClick={choose} disabled={busy}>
            {busy ? "Сканирую…" : "Выбрать папку"}
          </Button>
          <span className="onboarding__hint">Например, D:\Games</span>
        </div>
      </div>
    </main>
  );
}
