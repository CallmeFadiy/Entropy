import { useEffect, useState } from "react";

import { api } from "../api/client";
import type { CoversProgress } from "../api/types";

export function useCoversStatus() {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<CoversProgress | null>(null);

  useEffect(() => {
    let stopProgress: (() => void) | undefined;
    let stopDone: (() => void) | undefined;
    void api
      .onCoversProgress((event) => {
        setRunning(true);
        setProgress(event);
      })
      .then((unlisten) => {
        stopProgress = unlisten;
      });
    void api
      .onCoversDone(() => {
        setRunning(false);
        setProgress(null);
      })
      .then((unlisten) => {
        stopDone = unlisten;
      });
    return () => {
      stopProgress?.();
      stopDone?.();
    };
  }, []);

  return { running, progress };
}
