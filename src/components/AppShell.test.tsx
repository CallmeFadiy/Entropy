import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "../api/types";
import { AppShell } from "./AppShell";

const mocks = vi.hoisted(() => ({
  setSettings: vi.fn(),
  scanLibrary: vi.fn(),
  refreshCovers: vi.fn(),
  onScanError: vi.fn(),
  onScanDone: vi.fn(),
  onScanProgress: vi.fn(),
  onCoversProgress: vi.fn(),
  onCoversDone: vi.fn(),
  listGames: vi.fn(),
  onCoverUpdated: vi.fn(),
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

function renderShell(onSettingsChange = vi.fn()) {
  return render(
    <MemoryRouter>
      <AppShell settings={settings} onSettingsChange={onSettingsChange} />
    </MemoryRouter>,
  );
}

describe("AppShell", () => {
  beforeEach(() => {
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.setSettings.mockResolvedValue({
      ...settings,
      downloadCovers: false,
    });
    mocks.refreshCovers.mockResolvedValue(undefined);
    mocks.onScanError.mockResolvedValue(() => undefined);
    mocks.onScanDone.mockResolvedValue(() => undefined);
    mocks.onScanProgress.mockResolvedValue(() => undefined);
    mocks.onCoversProgress.mockResolvedValue(() => undefined);
    mocks.onCoversDone.mockResolvedValue(() => undefined);
    mocks.listGames.mockResolvedValue([]);
    mocks.onCoverUpdated.mockResolvedValue(() => undefined);
  });

  it("asks about Steam covers for an existing library", async () => {
    const onSettingsChange = vi.fn();
    renderShell(onSettingsChange);

    expect(
      await screen.findByText("Скачивать обложки из Steam?"),
    ).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Не сейчас" }));

    await waitFor(() =>
      expect(mocks.setSettings).toHaveBeenCalledWith({
        downloadCovers: false,
      }),
    );
    expect(onSettingsChange).toHaveBeenCalledWith({
      ...settings,
      downloadCovers: false,
    });
  });

  it("starts a cover refresh when enabled", async () => {
    renderShell();
    await screen.findByText("Скачивать обложки из Steam?");
    await userEvent.click(screen.getByRole("button", { name: "Включить" }));

    await waitFor(() => expect(mocks.refreshCovers).toHaveBeenCalled());
  });
});
