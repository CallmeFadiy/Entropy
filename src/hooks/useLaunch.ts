import { useCallback, useEffect, useState } from "react";

import { api } from "../api/client";
import { useToasts } from "./useToasts";
import { errorMessage } from "../lib/errors";

export type LaunchState = "idle" | "launching" | "running";

export function useLaunch(gameId: string, onEnded?: () => void) {
  const [state, setState] = useState<LaunchState>("idle");
  const [elevationRequired, setElevationRequired] = useState(false);
  const { push } = useToasts();

  const launch = useCallback(async () => {
    setState("launching");
    try {
      const result = await api.launchGame(gameId);
      if (result.status !== "running") {
        if (result.error === "elevation_required") {
          setElevationRequired(true);
        } else {
          push("error", result.error ?? "Не удалось запустить игру");
        }
        setState("idle");
        return;
      }

      let afterLaunch: "close" | "keep" = "keep";
      try {
        afterLaunch = (await api.getSettings()).afterLaunch;
      } catch {
        // If settings fail, keeping the window open is the safe choice.
      }
      if (afterLaunch === "close") {
        // Do not hide the launcher until the game has survived its first
        // moments. A stub launcher or a missing dependency can exit in under
        // a second; closing immediately makes Entropy look like it restarted
        // by itself and hides the real error.
        await new Promise((resolve) => window.setTimeout(resolve, 1500));
        try {
          const page = await api.getGame(gameId);
          const latest = page.sessions[0];
          if (latest?.status === "running") {
            await api.closeWindow();
            return;
          }
          const detail =
            latest?.error ??
            (latest?.exitCode !== null && latest?.exitCode !== undefined
              ? `код ${latest.exitCode}`
              : null);
          push(
            "error",
            detail
              ? `Игра завершилась сразу после запуска (${detail}). Проверьте exe и зависимости.`
              : "Игра завершилась сразу после запуска. Проверьте exe и зависимости.",
          );
        } catch (err) {
          push(
            "error",
            `Не удалось подтвердить запуск игры: ${errorMessage(err)}`,
          );
        }
        setState("idle");
        return;
      }
      setState("running");
    } catch (err) {
      push("error", errorMessage(err));
      setState("idle");
    }
  }, [gameId, push]);

  useEffect(() => {
    if (state !== "running") return;
    const timer = window.setInterval(async () => {
      try {
        const page = await api.getGame(gameId);
        const latest = page.sessions[0];
        if (!latest || latest.status !== "running") {
          setState("idle");
          onEnded?.();
        }
      } catch {
        // Keep polling; the tracker may still be writing the session.
      }
    }, 2000);
    return () => window.clearInterval(timer);
  }, [state, gameId, onEnded]);

  const launchUntracked = useCallback(async () => {
    try {
      await api.launchUntracked(gameId);
      setElevationRequired(false);
    } catch (err) {
      push("error", errorMessage(err));
    }
  }, [gameId, push]);

  return {
    state,
    launch,
    launchUntracked,
    elevationRequired,
    dismissElevation: () => setElevationRequired(false),
  };
}
