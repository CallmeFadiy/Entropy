import { BarChart3, Library, Settings, Tags } from "lucide-react";
import { Link, useLocation } from "react-router-dom";

import { toAssetUrl } from "../api/client";
import type { Settings as SettingsDto } from "../api/types";
import { useLibrary } from "../hooks/useLibrary";
import { formatDuration } from "../lib/format";
import { BrandMark } from "./BrandMark";

interface SidebarProps {
  settings: SettingsDto;
}

const items = [
  { to: "/", label: "Библиотека", icon: Library, match: ["/", "/game"] },
  { to: "/collections", label: "Коллекции", icon: Tags, match: ["/collections"] },
  { to: "/stats", label: "Статистика", icon: BarChart3, match: ["/stats"] },
  { to: "/settings", label: "Настройки", icon: Settings, match: ["/settings"] },
];

export function Sidebar({ settings }: SidebarProps) {
  const location = useLocation();
  const { games } = useLibrary();
  const recent = [...games]
    .filter((game) => game.status !== "missing" && !game.hidden)
    .sort((left, right) => {
      const leftTime = left.lastPlayed
        ? new Date(left.lastPlayed).getTime()
        : Number.NEGATIVE_INFINITY;
      const rightTime = right.lastPlayed
        ? new Date(right.lastPlayed).getTime()
        : Number.NEGATIVE_INFINITY;
      return rightTime - leftTime;
    })
    .slice(0, 6);

  return (
    <aside className="sidebar">
      <div className="brand">
        <BrandMark />
        <div className="brand__name">
          ENTROPY<span>LOCAL LIBRARY</span>
        </div>
      </div>

      <nav className="nav" aria-label="Навигация">
        {items.map(({ to, label, icon: Icon, match }) => {
          const active = match.some((prefix) =>
            prefix === "/"
              ? location.pathname === "/" || location.pathname.startsWith("/game")
              : location.pathname.startsWith(prefix),
          );
          return (
            <Link
              key={to}
              to={to}
              className={`nav__item${active ? " is-active" : ""}`}
            >
              <Icon size={15} strokeWidth={1.7} />
              <span>{label}</span>
            </Link>
          );
        })}
      </nav>

      <div className="sidebar__recent">
        <div className="sidebar__label">Недавние</div>
        {recent.map((game) => (
          <Link
            key={game.id}
            to={`/game/${game.id}`}
            className="sidebar__game"
            title={`${game.title} · ${formatDuration(game.totalSec)}`}
          >
            <img
              src={toAssetUrl(game.coverFile ?? game.heroFile) ?? undefined}
              alt=""
              loading="lazy"
            />
            <span>{game.title}</span>
          </Link>
        ))}
        {recent.length === 0 ? (
          <div className="sidebar__empty">Игр пока нет</div>
        ) : null}
      </div>

      <div className="sidebar__foot">
        <div className="root" title={settings.rootPath ?? ""}>
          <span className="sidebar__label">Корень</span>
          <span>{settings.rootPath ?? "папка не выбрана"}</span>
        </div>
        <div className="sidebar__status">
          <span
            className={`sidebar__status-dot${settings.steamgriddbEnabled ? " is-on" : ""}`}
          />
          SteamGridDB {settings.steamgriddbEnabled ? "включён" : "выключен"}
        </div>
        <div className="sidebar__status">
          <span className="sidebar__status-dot is-on" />
          Локальная библиотека
        </div>
      </div>
    </aside>
  );
}
