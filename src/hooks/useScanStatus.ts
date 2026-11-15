import { useEffect, useState } from "react";

import { api } from "../api/client";
import type { ScanProgress } from "../api/types";

export function useScanStatus() {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<ScanProgress | null>(null);

  useEffect(() => {
    let stopProgress: (() => void) | undefined;
    let stopDone: (() => void) | undefined;
    let stopError: (() => void) | undefined;
    void api
      .onScanProgress((event) => {
        setRunning(true);
        setProgress(event);
      })
      .then((unlisten) => {
        stopProgress = unlisten;
      });
    void api
      .onScanDone(() => {
        setRunning(false);
        setProgress(null);
      })
      .then((unlisten) => {
        stopDone = unlisten;
      });
    void api
      .onScanError(() => {
        setRunning(false);
        setProgress(null);
      })
      .then((unlisten) => {
        stopError = unlisten;
      });
    return () => {
      stopProgress?.();
      stopDone?.();
      stopError?.();
    };
  }, []);

  return { running, progress };
}
