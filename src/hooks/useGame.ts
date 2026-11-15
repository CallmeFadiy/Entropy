import { useCallback, useEffect, useState } from "react";

import { api } from "../api/client";
import type { GamePage } from "../api/types";
import { errorMessage } from "../lib/errors";

export function useGame(id: string) {
  const [page, setPage] = useState<GamePage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setLoading(true);
    try {
      setPage(await api.getGame(id));
      setError(null);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, [id]);

  useEffect(() => {
    void reload();
  }, [reload]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    void api
      .onGameSize((event) => {
        if (event.gameId !== id) return;
        setPage((current) =>
          current
            ? {
                ...current,
                installation: current.installation
                  ? { ...current.installation, installSizeBytes: event.bytes }
                  : current.installation,
              }
            : current,
        );
      })
      .then((unlisten) => {
        stop = unlisten;
      });
    return () => stop?.();
  }, [id]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    void api
      .onCoverUpdated((event) => {
        if (event.gameId !== id) return;
        void reload();
      })
      .then((unlisten) => {
        stop = unlisten;
      });
    return () => stop?.();
  }, [id, reload]);

  return { page, loading, error, reload, setPage };
}
