import { useLocation } from "react-router-dom";

import { useScanStatus } from "../hooks/useScanStatus";

export function Topbar() {
  const location = useLocation();
  const { running, progress } = useScanStatus();
  const checked = progress?.checked ?? 0;
  const total = progress?.total ?? null;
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
          : "ЛОКАЛЬНЫЙ ИНДЕКС"}
      </span>
      <div className="avatar" title="Локальный профиль">
        EN
      </div>
    </header>
  );
}
