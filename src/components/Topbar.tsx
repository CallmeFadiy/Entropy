import { Search } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useLocation, useNavigate } from "react-router-dom";

import { useCoversStatus } from "../hooks/useCoversStatus";
import { useScanStatus } from "../hooks/useScanStatus";

export function Topbar() {
  const location = useLocation();
  const navigate = useNavigate();
  const [query, setQuery] = useState("");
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
        : location.pathname === "/collections"
          ? "COLLECTIONS"
          : "LIBRARY";

  function submit(event: FormEvent) {
    event.preventDefault();
    const value = query.trim();
    navigate(value ? `/?q=${encodeURIComponent(value)}` : "/");
  }

  return (
    <header className="topbar">
      <div className="topbar__title">ENTROPY // {section}</div>
      <form className="topbar__search" onSubmit={submit}>
        <Search size={14} strokeWidth={1.8} />
        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Поиск по библиотеке, коллекциям и тегам"
          aria-label="Глобальный поиск"
        />
      </form>
      <div className="topbar__spacer" />
      <span className="scan-state" aria-live="polite">
        {running
          ? total
            ? `СКАН ${checked}/${total}`
            : "СКАН…"
          : covers.running
            ? coverTotal
              ? `ОБЛОЖКИ ${coverDone}/${coverTotal}`
              : "ОБЛОЖКИ…"
            : "ЛОКАЛЬНО"}
      </span>
      <span className="topbar__pill">
        <span />
        OFFLINE-FIRST
      </span>
      <div className="avatar" title="Локальный профиль">
        EN
      </div>
    </header>
  );
}
