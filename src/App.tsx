import { useEffect, useState } from "react";
import { Navigate, Route, Routes, useNavigate } from "react-router-dom";

import { api } from "./api/client";
import type { Settings } from "./api/types";
import { AppShell } from "./components/AppShell";
import { BrandMark } from "./components/BrandMark";
import { useToasts } from "./hooks/useToasts";
import { errorMessage } from "./lib/errors";
import { GamePage } from "./pages/GamePage";
import { CollectionsPage } from "./pages/CollectionsPage";
import { LibraryPage } from "./pages/LibraryPage";
import { OnboardingPage } from "./pages/OnboardingPage";
import { SettingsPage } from "./pages/SettingsPage";
import { StatsPage } from "./pages/StatsPage";

export default function App() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const navigate = useNavigate();
  const { push } = useToasts();

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [loaded, route] = await Promise.all([
          api.getSettings(),
          api.initialRoute(),
        ]);
        if (!alive) return;
        setSettings(loaded);
        await api.uiReady();
        if (loaded.rootPath) {
          void api.scanLibrary().catch(() => undefined);
        }
        if (route.error) {
          push("error", "Не удалось запустить игру. Проверьте путь к exe.");
        }
        if (route.adminRestart) {
          push(
            "info",
            "Entropy перезапущен от администратора — время игры будет записываться.",
          );
        }
        if (route.gameId) {
          navigate(`/game/${route.gameId}`, {
            state: { autoLaunch: route.launch === true },
          });
        }
      } catch (error) {
        if (alive) {
          setLoadError(errorMessage(error));
          push("error", errorMessage(error));
        }
      } finally {
        if (alive) setLoading(false);
      }
    })();
    return () => {
      alive = false;
    };
  }, [navigate, push]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    void api.onOpenGame((gameId) => navigate(`/game/${gameId}`)).then((unlisten) => {
      stop = unlisten;
    });
    return () => stop?.();
  }, [navigate]);

  if (loading) {
    return (
      <main className="splash">
        <BrandMark />
        <span>Загружаю библиотеку…</span>
      </main>
    );
  }

  if (!settings?.rootPath) {
    return <OnboardingPage onComplete={setSettings} />;
  }

  return (
    <Routes>
      <Route
        element={
          <AppShell settings={settings} onSettingsChange={setSettings} />
        }
      >
        <Route index element={<LibraryPage />} />
        <Route path="collections" element={<CollectionsPage />} />
        <Route path="game/:id" element={<GamePage />} />
        <Route path="stats" element={<StatsPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  );
}
