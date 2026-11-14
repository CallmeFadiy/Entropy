import { useState } from "react";

import { api } from "../api/client";
import type { Settings } from "../api/types";
import { errorMessage } from "../lib/errors";
import { Button } from "../components/Button";

interface OnboardingPageProps {
  onComplete: (settings: Settings) => void;
}

export function OnboardingPage({ onComplete }: OnboardingPageProps) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function choose() {
    setBusy(true);
    setError(null);
    try {
      const root = await api.pickRootFolder();
      if (!root) return;
      const settings = await api.setSettings({ rootPath: root });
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
          <div className="brand__mark">A</div>
          <div className="brand__name">
            Antropic<span>Launcher</span>
          </div>
        </div>
        <p className="onboarding__kicker">Локальная библиотека</p>
        <h1>Выберите папку с играми</h1>
        <p className="onboarding__text">
          Лаунчер не копирует и не изменяет игры. Каждая подпапка — отдельная игра.
          Данные и статистика хранятся только на этом компьютере.
        </p>
        {error ? <div className="form-error">{error}</div> : null}
        <div className="onboarding__actions">
          <Button variant="primary" onClick={choose} disabled={busy}>
            {busy ? "Сканирую…" : "Выбрать папку"}
          </Button>
          <span className="onboarding__hint">Например, D:\Games</span>
        </div>
        <div className="onboarding__foot">
          <span>Офлайн</span>
          <span>Без аккаунта</span>
          <span>SQLite</span>
        </div>
      </div>
    </main>
  );
}
