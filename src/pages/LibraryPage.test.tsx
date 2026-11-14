import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { LibraryPage } from "./LibraryPage";
import { ToastProvider } from "../hooks/useToasts";
import type { GameCard } from "../api/types";

const games: GameCard[] = [
  {
    id: "ashen",
    title: "Ashen Vale",
    coverFile: null,
    accent: "#d9a441",
    totalSec: 153_720,
    sessionCount: 63,
    lastPlayed: "2026-11-14T20:00:00Z",
    addedAt: "2026-01-01T00:00:00Z",
    status: "installed",
    favorite: false,
  },
  {
    id: "steel",
    title: "Стальная Тень",
    coverFile: null,
    accent: "#d05a5a",
    totalSec: 65_880,
    sessionCount: 31,
    lastPlayed: "2026-10-24T19:00:00Z",
    addedAt: "2026-01-01T00:00:00Z",
    status: "missing",
    favorite: false,
  },
];

const mocks = vi.hoisted(() => ({
  listGames: vi.fn(),
  toggleFavorite: vi.fn(),
  onScanDone: vi.fn(),
}));

vi.mock("../api/client", () => ({
  api: mocks,
  toAssetUrl: (path: string | null) => path,
}));

function renderPage() {
  return render(
    <ToastProvider>
      <MemoryRouter>
        <LibraryPage />
      </MemoryRouter>
    </ToastProvider>,
  );
}

describe("LibraryPage", () => {
  beforeEach(() => {
    mocks.listGames.mockReset();
    mocks.toggleFavorite.mockReset();
    mocks.onScanDone.mockReset();
    mocks.listGames.mockResolvedValue(games);
    mocks.toggleFavorite.mockResolvedValue(true);
    mocks.onScanDone.mockResolvedValue(() => undefined);
  });

  it("renders cards and the missing badge", async () => {
    renderPage();
    expect(await screen.findAllByTestId("game-card")).toHaveLength(2);
    expect(screen.getByText("Не найдена")).toBeInTheDocument();
  });

  it("filters with the Cyrillic search", async () => {
    renderPage();
    await screen.findAllByTestId("game-card");
    await userEvent.type(screen.getByLabelText("Поиск по библиотеке"), "тень");
    expect(screen.getAllByTestId("game-card")).toHaveLength(1);
    expect(screen.getByText("Стальная Тень")).toBeInTheDocument();
  });
});
