import { Outlet } from "react-router-dom";

import type { Settings } from "../api/types";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export function AppShell({ settings }: { settings: Settings }) {
  return (
    <div className="app" data-testid="app">
      <Sidebar settings={settings} />
      <div className="app__main">
        <Topbar />
        <main className="content">
          <Outlet />
        </main>
      </div>
    </div>
  );
}
