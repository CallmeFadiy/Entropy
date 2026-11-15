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
  cancelScan: vi.fn(),
  onScanProgress: vi.fn(),
  onScanDone: vi.fn(),
  onScanError: vi.fn(),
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
    mocks.cancelScan.mockResolvedValue(undefined);
    mocks.onScanProgress.mockResolvedValue(() => undefined);
    mocks.onScanDone.mockResolvedValue(() => undefined);
    mocks.onScanError.mockResolvedValue(() => undefined);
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

  it("starts a scan and creates a backup", async () => {
    renderPage();
    await screen.findByText("Библиотека");
    await userEvent.click(screen.getByRole("button", { name: /Сканировать/ }));
    await waitFor(() => expect(mocks.scanLibrary).toHaveBeenCalled());
    await userEvent.click(screen.getByRole("button", { name: /Сделать копию/ }));
    await waitFor(() => expect(mocks.makeBackup).toHaveBeenCalled());
  });
});
