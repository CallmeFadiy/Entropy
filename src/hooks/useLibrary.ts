import { useCallback, useEffect, useState } from "react";

import { api } from "../api/client";
import type { GameCard } from "../api/types";
import { errorMessage } from "../lib/errors";

export function useLibrary() {
  const [games, setGames] = useState<GameCard[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setLoading(true);
    try {
      setGames(await api.listGames());
      setError(null);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    void api.onScanDone(() => {
      void reload();
    }).then((unlisten) => {
      stop = unlisten;
    });
    return () => stop?.();
  }, [reload]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    void api
      .onCoverUpdated((event) => {
        setGames((current) =>
          current.map((game) =>
            game.id === event.gameId
              ? {
                  ...game,
                  coverFile: event.coverFile,
                  backdropFile: event.backdropFile,
                  heroFile: event.heroFile,
                  logoFile: event.logoFile,
                  accent: event.accent ?? game.accent,
                }
              : game,
          ),
        );
      })
      .then((unlisten) => {
        stop = unlisten;
      });
    return () => stop?.();
  }, []);

  return { games, loading, error, reload };
}
