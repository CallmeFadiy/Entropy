import { useCallback, useEffect, useState } from "react";

import { api } from "../api/client";
import type { StatsPage } from "../api/types";
import { errorMessage } from "../lib/errors";

export function useStats(periodDays: number | null) {
  const [stats, setStats] = useState<StatsPage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setLoading(true);
    try {
      setStats(await api.getStats(periodDays));
      setError(null);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, [periodDays]);

  useEffect(() => {
    void reload();
  }, [reload]);

  return { stats, loading, error, reload };
}
