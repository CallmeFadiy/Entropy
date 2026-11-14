import {
  BarChart3,
  Clock3,
  Folder,
  Library,
  Settings,
  Star,
} from "lucide-react";
import { Link, useLocation } from "react-router-dom";

import type { Settings as SettingsDto } from "../api/types";

interface SidebarProps {
  settings: SettingsDto;
}

export function Sidebar({ settings }: SidebarProps) {
  const location = useLocation();
  const params = new URLSearchParams(location.search);
  const onLibrary = location.pathname === "/";
  const recent = onLibrary && params.get("sort") === "lastPlayed";
  const favorites = onLibrary && params.get("filter") === "favorites";
  const library = onLibrary && !recent && !favorites;

  const items = [
    { to: "/", label: "Библиотека", icon: Library, active: library },
    {
      to: "/?sort=lastPlayed",
      label: "Недавние",
      icon: Clock3,
      active: recent,
    },
    {
      to: "/?filter=favorites",
      label: "Избранное",
      icon: Star,
      active: favorites,
    },
    {
      to: "/stats",
      label: "Статистика",
      icon: BarChart3,
      active: location.pathname === "/stats",
    },
    {
      to: "/settings",
      label: "Настройки",
      icon: Settings,
      active: location.pathname === "/settings",
    },
  ];

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand__mark">A</div>
        <div className="brand__name">
          Antropic<span>Launcher</span>
        </div>
      </div>

      <nav className="nav" aria-label="Разделы">
        {items.map(({ to, label, icon: Icon, active }) => (
          <Link
            key={label}
            to={to}
            className={`nav__item${active ? " is-active" : ""}`}
          >
            <Icon size={17} strokeWidth={1.8} />
            <span>{label}</span>
          </Link>
        ))}
      </nav>

      <div className="sidebar__foot">
        <div className="root" title={settings.rootPath ?? ""}>
          <Folder size={14} strokeWidth={1.8} />
          <span>{settings.rootPath ?? "Папка не выбрана"}</span>
        </div>
        <div className="root-meta">Локальная библиотека</div>
      </div>
    </aside>
  );
}
