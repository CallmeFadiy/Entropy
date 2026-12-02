import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { GamePage, InstallationStatus } from "../api/types";
import { ToastProvider } from "../hooks/useToasts";
import { GamePage as GamePageView } from "./GamePage";

const mocks = vi.hoisted(() => ({
  getGame: vi.fn(),
  onGameSize: vi.fn(),
  onCoverUpdated: vi.fn(),
  refreshInstallSize: vi.fn(),
  refreshCover: vi.fn(),
  updateGame: vi.fn(),
  chooseExe: vi.fn(),
  relinkGame: vi.fn(),
  deleteGame: vi.fn(),
  launchGame: vi.fn(),
  openGameFolder: vi.fn(),
  pickImage: vi.fn(),
  pickExe: vi.fn(),
  setGameCover: vi.fn(),
}));

vi.mock("../api/client", () => ({
  api: mocks,
  toAssetUrl: (path: string | null) => path,
}));

function page(
  status: InstallationStatus,
  options: { needsChoice?: boolean; withCandidates?: boolean } = {},
): GamePage {
  return {
    game: {
      id: "ashen",
      title: "Ashen Vale",
      description: "Мрачное фэнтези о страннике.",
      notes: "Сохранить перед мостом.",
      developer: "Grey Lantern",
      releaseYear: 2024,
      tags: ["RPG", "Открытый мир"],
      coverFile: null,
      backdropFile: null,
      heroFile: null,
      logoFile: null,
      accent: "#d9a441",
      coverSource: null,
      hidden: false,
      manualFields: [],
    },
    installation: {
      id: "i1",
      rootPath: "D:\\Games\\Ashen Vale",
      exePath: "D:\\Games\\Ashen Vale\\AshenVale.exe",
      workingDir: "D:\\Games\\Ashen Vale",
      args: "",
      status,
      candidates: options.withCandidates
        ? [
            {
              path: "D:\\Games\\Ashen Vale\\Ashen Vale.exe",
              score: 100,
              productName: null,
              size: 1,
            },
            {
              path: "D:\\Games\\Ashen Vale\\AshenVale.exe",
              score: 100,
              productName: null,
              size: 1,
            },
          ]
        : [],
      manualFields: [],
      exeSize: 18_400_000_000,
      installSizeBytes: 19_756_849_561,
      version: "1.3.2",
    },
    stats: { totalSec: 153_720, sessionCount: 63, lastPlayed: "2026-11-14T20:00:00Z" },
    sessions: [
      {
        id: "s1",
        startedAt: "2026-11-14T20:00:00Z",
        endedAt: "2026-11-14T21:00:00Z",
        durationSec: 3_600,
        exitCode: 0,
        status: "ended",
        error: null,
      },
    ],
    needsChoice: options.needsChoice ?? false,
    collections: [],
  };
}

function renderPage() {
  return render(
    <ToastProvider>
      <MemoryRouter initialEntries={["/game/ashen"]}>
        <Routes>
          <Route path="/game/:id" element={<GamePageView />} />
        </Routes>
      </MemoryRouter>
    </ToastProvider>,
  );
}

describe("GamePage", () => {
  beforeEach(() => {
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.onGameSize.mockResolvedValue(() => undefined);
    mocks.onCoverUpdated.mockResolvedValue(() => undefined);
    mocks.refreshCover.mockResolvedValue(undefined);
    mocks.refreshInstallSize.mockResolvedValue(19_756_849_561);
    mocks.launchGame.mockResolvedValue({
      status: "running",
      sessionId: "s2",
      error: null,
    });
    mocks.updateGame.mockImplementation(async () => page("installed"));
    mocks.chooseExe.mockImplementation(async () => page("installed"));
  });

  it("shows a missing game with preserved stats", async () => {
    mocks.getGame.mockResolvedValue(page("missing"));
    renderPage();
    expect(await screen.findByTestId("missing-banner")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Не найдена" })).toBeDisabled();
    expect(screen.getAllByText("42,7 ч").length).toBeGreaterThan(0);
  });

  it("shows exe candidates for needsChoice and chooses one", async () => {
    mocks.getGame.mockResolvedValue(
      page("needsChoice", { needsChoice: true, withCandidates: true }),
    );
    renderPage();
    expect(
      await screen.findByText(/Выберите файл запуска/),
    ).toBeInTheDocument();
    await userEvent.click(screen.getByText("Ashen Vale.exe"));
    await waitFor(() =>
      expect(mocks.chooseExe).toHaveBeenCalledWith(
        "ashen",
        "D:\\Games\\Ashen Vale\\Ashen Vale.exe",
      ),
    );
  });

  it("saves edits through the dialog", async () => {
    mocks.getGame.mockResolvedValue(page("installed"));
    renderPage();
    await userEvent.click((await screen.findAllByRole("button", { name: "Изменить" }))[0]);
    const input = screen.getByLabelText("Название");
    await userEvent.clear(input);
    await userEvent.type(input, "Ashen Vale II");
    await userEvent.click(screen.getByRole("button", { name: "Сохранить" }));
    await waitFor(() =>
      expect(mocks.updateGame).toHaveBeenCalledWith(
        "ashen",
        expect.objectContaining({ title: "Ashen Vale II" }),
      ),
    );
  });

  it("shows the cover source and refreshes a non-manual cover", async () => {
    const value = page("installed");
    value.game.coverSource = "steam_cdn";
    mocks.getGame.mockResolvedValue(value);
    renderPage();
    expect(await screen.findByText("Обложка: Steam")).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: /Обновить обложку/ }),
    );
    await waitFor(() => expect(mocks.refreshCover).toHaveBeenCalledWith("ashen"));
  });

  it("hides the refresh button for a manual cover", async () => {
    const value = page("installed");
    value.game.coverSource = "manual";
    value.game.manualFields = ["cover"];
    mocks.getGame.mockResolvedValue(value);
    renderPage();
    await screen.findByText("Ashen Vale");
    expect(
      screen.queryByRole("button", { name: /Обновить обложку/ }),
    ).not.toBeInTheDocument();
  });
});
