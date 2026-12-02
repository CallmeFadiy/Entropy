import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import App from "./App";
import { ToastProvider } from "./hooks/useToasts";
import type { Settings } from "./api/types";

const mocks = vi.hoisted(() => ({
  getSettings: vi.fn(),
  initialRoute: vi.fn(),
  uiReady: vi.fn(),
  pickRootFolder: vi.fn(),
  setSettings: vi.fn(),
  scanLibrary: vi.fn(),
  refreshCovers: vi.fn(),
  listGames: vi.fn(),
  listCollections: vi.fn(),
  onScanDone: vi.fn(),
  onScanError: vi.fn(),
  onScanProgress: vi.fn(),
  onCoversProgress: vi.fn(),
  onCoverUpdated: vi.fn(),
  onCoversDone: vi.fn(),
  onOpenGame: vi.fn(),
}));

vi.mock("./api/client", () => ({
  api: mocks,
  toAssetUrl: (path: string | null) => path,
}));

function settings(rootPath: string | null): Settings {
  return {
    rootPath,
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
}

function renderApp() {
  return render(
    <ToastProvider>
      <MemoryRouter>
        <App />
      </MemoryRouter>
    </ToastProvider>,
  );
}

describe("App", () => {
  beforeEach(() => {
    mocks.getSettings.mockReset();
    mocks.initialRoute.mockReset();
    mocks.uiReady.mockReset();
    mocks.uiReady.mockResolvedValue(undefined);
    mocks.initialRoute.mockResolvedValue({ gameId: null, error: null });
    mocks.scanLibrary.mockResolvedValue(undefined);
    mocks.listGames.mockResolvedValue([]);
    mocks.listCollections.mockResolvedValue([]);
    mocks.onScanDone.mockResolvedValue(() => undefined);
    mocks.onScanError.mockResolvedValue(() => undefined);
    mocks.onScanProgress.mockResolvedValue(() => undefined);
    mocks.onCoversProgress.mockResolvedValue(() => undefined);
    mocks.onCoverUpdated.mockResolvedValue(() => undefined);
    mocks.onCoversDone.mockResolvedValue(() => undefined);
    mocks.onOpenGame.mockResolvedValue(() => undefined);
  });

  it("shows onboarding when no root folder is configured", async () => {
    mocks.getSettings.mockResolvedValue(settings(null));
    renderApp();
    expect(
      await screen.findByText("Выберите папку с играми"),
    ).toBeInTheDocument();
  });

  it("shows the library shell and starts an automatic scan", async () => {
    mocks.getSettings.mockResolvedValue(settings("D:\\Games"));
    renderApp();
    expect(
      await screen.findByRole("heading", { name: "Библиотека" }),
    ).toBeInTheDocument();
    expect(screen.getByTestId("app")).toBeInTheDocument();
    expect(mocks.scanLibrary).toHaveBeenCalled();
  });
});
