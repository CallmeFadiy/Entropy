import { useLocation } from "react-router-dom";

import { useCoversStatus } from "../hooks/useCoversStatus";
import { useScanStatus } from "../hooks/useScanStatus";

export function Topbar() {
  const location = useLocation();
  const { running, progress } = useScanStatus();
  const covers = useCoversStatus();
  const checked = progress?.checked ?? 0;
  const total = progress?.total ?? null;
  const coverDone = covers.progress?.done ?? 0;
  const coverTotal = covers.progress?.total ?? 0;
  const section = location.pathname.startsWith("/game")
    ? "GAME"
    : location.pathname === "/stats"
      ? "STATS"
      : location.pathname === "/settings"
        ? "SETTINGS"
        : "LIBRARY";

  return (
    <header className="topbar">
      <div className="topbar__title">ENTROPY // {section}</div>
      <div className="topbar__spacer" />
      <span className="scan-state" aria-live="polite">
        {running
          ? total
            ? `ИНДЕКСИРУЮ ${checked}/${total}`
            : "ИНДЕКСИРУЮ…"
          : covers.running
            ? coverTotal
              ? `ОБЛОЖКИ ${coverDone}/${coverTotal}`
              : "ОБЛОЖКИ…"
            : "ЛОКАЛЬНЫЙ ИНДЕКС"}
      </span>
      <div className="avatar" title="Локальный профиль">
        EN
      </div>
    </header>
  );
}
