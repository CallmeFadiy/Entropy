import { useCallback, useEffect, useState } from "react";

import { api } from "../api/client";
import type { ScanProgress } from "../api/types";
import { errorMessage } from "../lib/errors";

export function useScanStatus() {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let stopProgress: (() => void) | undefined;
    let stopDone: (() => void) | undefined;
    let stopError: (() => void) | undefined;
    void api.onScanProgress((event) => {
      setRunning(true);
      setProgress(event);
    }).then((unlisten) => {
      stopProgress = unlisten;
    });
    void api.onScanDone(() => {
      setRunning(false);
      setProgress(null);
    }).then((unlisten) => {
      stopDone = unlisten;
    });
    void api.onScanError((message) => {
      setRunning(false);
      setError(message);
    }).then((unlisten) => {
      stopError = unlisten;
    });
    return () => {
      stopProgress?.();
      stopDone?.();
      stopError?.();
    };
  }, []);

  const scan = useCallback(async () => {
    setRunning(true);
    setProgress(null);
    setError(null);
    try {
      await api.scanLibrary();
    } catch (err) {
      setRunning(false);
      setError(errorMessage(err));
    }
  }, []);

  const cancel = useCallback(async () => {
    try {
      await api.cancelScan();
    } catch (err) {
      setError(errorMessage(err));
    }
  }, []);

  return { running, progress, error, scan, cancel, clearError: () => setError(null) };
}
