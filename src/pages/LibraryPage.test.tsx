import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { LibraryPage } from "./LibraryPage";
import type { GameCard } from "../api/types";

const games: GameCard[] = [
  {
    id: "steel",
    title: "Стальная Тень",
    coverFile: null,
    backdropFile: null,
    heroFile: null,
    logoFile: null,
    accent: "#d05a5a",
    totalSec: 65_880,
    sessionCount: 31,
    lastPlayed: "2026-10-24T19:00:00Z",
    addedAt: "2026-01-01T00:00:00Z",
    status: "missing",
    hidden: false,
    tags: [],
    collectionIds: [],
  },
  {
    id: "ashen",
    title: "Ashen Vale",
    coverFile: null,
    backdropFile: null,
    heroFile: null,
    logoFile: null,
    accent: "#d9a441",
    totalSec: 153_720,
    sessionCount: 63,
    lastPlayed: "2026-11-14T20:00:00Z",
    addedAt: "2026-01-01T00:00:00Z",
    status: "installed",
    hidden: false,
    tags: [],
    collectionIds: [],
  },
];

const mocks = vi.hoisted(() => ({
  listGames: vi.fn(),
  getSettings: vi.fn(),
  listCollections: vi.fn(),
  onScanDone: vi.fn(),
  onCoverUpdated: vi.fn(),
}));

vi.mock("../api/client", () => ({
  api: mocks,
  toAssetUrl: (path: string | null) => path,
}));

const hiddenGame: GameCard = {
  id: "hidden",
  title: "Скрытая Игра",
  coverFile: null,
  backdropFile: null,
  heroFile: null,
  logoFile: null,
  accent: null,
  totalSec: 600,
  sessionCount: 1,
  lastPlayed: null,
  addedAt: "2026-01-01T00:00:00Z",
  status: "installed",
  hidden: true,
  tags: [],
  collectionIds: [],
};

function renderPage() {
  return render(
    <MemoryRouter>
      <LibraryPage />
    </MemoryRouter>,
  );
}

describe("LibraryPage", () => {
  beforeEach(() => {
    mocks.listGames.mockReset();
    mocks.getSettings.mockReset();
    mocks.onScanDone.mockReset();
    mocks.onCoverUpdated.mockReset();
    mocks.listGames.mockResolvedValue(games);
    mocks.getSettings.mockResolvedValue({ showHidden: false });
    mocks.listCollections.mockResolvedValue([]);
    mocks.onScanDone.mockResolvedValue(() => undefined);
    mocks.onCoverUpdated.mockResolvedValue(() => undefined);
  });

  it("puts installed games before missing games", async () => {
    renderPage();
    const cards = await screen.findAllByTestId("game-card");
    expect(cards).toHaveLength(2);
    expect(cards[0]).toHaveTextContent("Ashen Vale");
    expect(cards[0]).toHaveAttribute("data-status", "installed");
    expect(cards[1]).toHaveTextContent("Стальная Тень");
    expect(cards[1]).toHaveAttribute("data-status", "missing");
    expect(screen.getAllByText("Установлены").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Не найдены").length).toBeGreaterThan(0);
  });

  it("searches both groups by a Cyrillic query", async () => {
    renderPage();
    await screen.findAllByTestId("game-card");
    await userEvent.type(screen.getByLabelText("Поиск по библиотеке"), "тень");
    const cards = screen.getAllByTestId("game-card");
    expect(cards).toHaveLength(1);
    expect(cards[0]).toHaveTextContent("Стальная Тень");
  });

  it("hides hidden games by default", async () => {
    mocks.listGames.mockResolvedValue([...games, hiddenGame]);
    renderPage();
    const cards = await screen.findAllByTestId("game-card");
    expect(cards).toHaveLength(2);
    expect(screen.queryByText("Скрытые")).not.toBeInTheDocument();
    expect(screen.queryByText("Скрытая Игра")).not.toBeInTheDocument();
  });

  it("shows a hidden group when the setting is enabled", async () => {
    mocks.listGames.mockResolvedValue([...games, hiddenGame]);
    mocks.getSettings.mockResolvedValue({ showHidden: true });
    renderPage();
    const cards = await screen.findAllByTestId("game-card");
    expect(cards).toHaveLength(3);
    expect(screen.getAllByText("Скрытые").length).toBeGreaterThan(0);
    expect(cards[2]).toHaveAttribute("data-hidden", "true");
    expect(cards[2]).toHaveTextContent("Скрытая Игра");
  });
});
