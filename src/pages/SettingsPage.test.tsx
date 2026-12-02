import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "../api/types";
import { ToastProvider } from "../hooks/useToasts";
import { SettingsPage } from "./SettingsPage";

const mocks = vi.hoisted(() => ({
  getSettings: vi.fn(),
  setSettings: vi.fn(),
  scanLibrary: vi.fn(),
  refreshCovers: vi.fn(),
  onCoversProgress: vi.fn(),
  onCoversDone: vi.fn(),
  makeBackup: vi.fn(),
  openDataFolder: vi.fn(),
  openLogs: vi.fn(),
  pickRootFolder: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

const settings: Settings = {
  rootPath: "D:\\Games",
  afterLaunch: "close",
  returnAfterGame: true,
  downloadCovers: null,
  showHidden: false,
  steamgriddbEnabled: false,
  steamgriddbApiKey: null,
  dataDir: "C:\\data",
  dbPath: "C:\\data\\library.db",
  appVersion: "0.1.0",
};

describe("SettingsPage", () => {
  beforeEach(() => {
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.getSettings.mockResolvedValue(settings);
    mocks.setSettings.mockImplementation(async (patch: Partial<Settings>) => ({
      ...settings,
      ...patch,
    }));
    mocks.scanLibrary.mockResolvedValue(undefined);
    mocks.refreshCovers.mockResolvedValue(undefined);
    mocks.onCoversProgress.mockResolvedValue(() => undefined);
    mocks.onCoversDone.mockResolvedValue(() => undefined);
    mocks.makeBackup.mockResolvedValue("C:\\data\\backups\\library.db");
    mocks.openDataFolder.mockResolvedValue(undefined);
    mocks.openLogs.mockResolvedValue(undefined);
    mocks.pickRootFolder.mockResolvedValue("D:\\Games");
  });

  function renderPage() {
    return render(
      <ToastProvider>
        <SettingsPage />
      </ToastProvider>,
    );
  }

  it("saves the after-launch mode", async () => {
    renderPage();
    await screen.findByText("Библиотека");
    await userEvent.click(screen.getByLabelText("Оставить открытым"));
    await waitFor(() =>
      expect(mocks.setSettings).toHaveBeenCalledWith({ afterLaunch: "keep" }),
    );
  });

  it("creates a backup and has no manual scan button", async () => {
    renderPage();
    await screen.findByText("Библиотека");
    expect(
      screen.queryByRole("button", { name: /Сканировать/ }),
    ).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /Сделать копию/ }));
    await waitFor(() => expect(mocks.makeBackup).toHaveBeenCalled());
  });

  it("toggles cover downloads and refreshes covers", async () => {
    renderPage();
    await screen.findByText("Библиотека");
    await userEvent.click(
      screen.getByLabelText("Скачивать обложки из Steam"),
    );
    await waitFor(() =>
      expect(mocks.setSettings).toHaveBeenCalledWith({ downloadCovers: true }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: /Обновить все обложки/ }),
    );
    await waitFor(() => expect(mocks.refreshCovers).toHaveBeenCalled());
  });
});
