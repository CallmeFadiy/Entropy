import { BarChart3, Folder, Library, Settings } from "lucide-react";
import { Link, useLocation } from "react-router-dom";

import type { Settings as SettingsDto } from "../api/types";
import { BrandMark } from "./BrandMark";

interface SidebarProps {
  settings: SettingsDto;
}

const items = [
  { to: "/", label: "Библиотека", num: "01", icon: Library },
  { to: "/stats", label: "Статистика", num: "02", icon: BarChart3 },
  { to: "/settings", label: "Настройки", num: "03", icon: Settings },
];

export function Sidebar({ settings }: SidebarProps) {
  const location = useLocation();

  return (
    <aside className="sidebar">
      <div className="brand">
        <BrandMark />
        <div className="brand__name">
          ENTROPY<span>LOCAL LIBRARY</span>
        </div>
      </div>

      <nav className="nav" aria-label="Разделы">
        {items.map(({ to, label, num, icon: Icon }) => {
          const active =
            to === "/" ? location.pathname === "/" : location.pathname === to;
          return (
            <Link
              key={to}
              to={to}
              className={`nav__item${active ? " is-active" : ""}`}
            >
              <span className="nav__num">{num}</span>
              <Icon size={15} strokeWidth={1.7} />
              <span>{label}</span>
            </Link>
          );
        })}
      </nav>

      <div className="sidebar__foot">
        <div className="root" title={settings.rootPath ?? ""}>
          <Folder size={13} strokeWidth={1.8} />
          <span>{settings.rootPath ?? "Папка не выбрана"}</span>
        </div>
        <div className="root-meta">Локальный индекс</div>
      </div>
    </aside>
  );
}
