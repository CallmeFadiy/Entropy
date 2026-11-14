import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";

import { mockApi } from "./mock";
import type {
  GameCard,
  GamePage,
  GameSizeEvent,
  InitialRoute,
  LaunchResult,
  ScanProgress,
  ScanSummary,
  Settings,
  SettingsPatch,
  StatsPage,
  UpdateGamePatch,
} from "./types";

const isMock = import.meta.env.VITE_MOCK === "1";

const realApi = {
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (patch: SettingsPatch) => invoke<Settings>("set_settings", { patch }),
  listGames: () => invoke<GameCard[]>("list_games"),
  getGame: (id: string) => invoke<GamePage>("get_game", { id }),
  updateGame: (id: string, patch: UpdateGamePatch) =>
    invoke<GamePage>("update_game", { id, patch }),
  setGameCover: (id: string, path: string) =>
    invoke<GamePage>("set_game_cover", { id, path }),
  toggleFavorite: (id: string) => invoke<boolean>("toggle_favorite", { id }),
  chooseExe: (id: string, path: string) =>
    invoke<GamePage>("choose_exe", { id, path }),
  relinkGame: (id: string, exe: string) =>
    invoke<GamePage>("relink_game", { id, exe }),
  deleteGame: (id: string) => invoke<void>("delete_game", { id }),
  getStats: (periodDays: number | null) =>
    invoke<StatsPage>("get_stats", { periodDays }),
  scanLibrary: () => invoke<void>("scan_library"),
  cancelScan: () => invoke<void>("cancel_scan"),
  launchGame: (id: string) =>
    invoke<LaunchResult>("launch_game", { gameId: id }),
  launchUntracked: (id: string) => invoke<void>("launch_untracked", { id }),
  makeBackup: () => invoke<string>("make_backup"),
  initialRoute: () => invoke<InitialRoute>("initial_route"),
  refreshInstallSize: (id: string) =>
    invoke<number | null>("refresh_install_size", { gameId: id }),
  openDataFolder: () => invoke<void>("open_data_folder"),
  openGameFolder: (id: string) => invoke<void>("open_game_folder", { id }),
  openLogs: () => invoke<void>("open_logs"),
  uiReady: () => invoke<void>("ui_ready"),
  onScanProgress: (listener: (event: ScanProgress) => void) =>
    listen<ScanProgress>("scan:progress", (event) => listener(event.payload)),
  onScanDone: (listener: (summary: ScanSummary) => void) =>
    listen<ScanSummary>("scan:done", (event) => listener(event.payload)),
  onScanError: (listener: (message: string) => void) =>
    listen<string>("scan:error", (event) => listener(event.payload)),
  onGameSize: (listener: (event: GameSizeEvent) => void) =>
    listen<GameSizeEvent>("game:size", (event) => listener(event.payload)),
  onOpenGame: (listener: (gameId: string) => void) =>
    listen<string>("open-game", (event) => listener(event.payload)),
  pickRootFolder: async (): Promise<string | null> => {
    const result = await open({ directory: true, multiple: false });
    return typeof result === "string" ? result : null;
  },
  pickImage: async (): Promise<string | null> => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Изображения", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    return typeof result === "string" ? result : null;
  },
  pickExe: async (): Promise<string | null> => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Исполняемые файлы", extensions: ["exe"] }],
    });
    return typeof result === "string" ? result : null;
  },
  closeWindow: async () => {
    await getCurrentWindow().close();
  },
};

export const api = (isMock ? mockApi : realApi) as typeof realApi;

export function toAssetUrl(path: string | null): string | null {
  if (!path) return null;
  return isMock ? path : convertFileSrc(path);
}
