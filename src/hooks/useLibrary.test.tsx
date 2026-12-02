import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { CoverUpdated, GameCard } from "../api/types";
import { useLibrary } from "./useLibrary";

const mocks = vi.hoisted(() => ({
  listGames: vi.fn(),
  onScanDone: vi.fn(),
  onCoverUpdated: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

const games: GameCard[] = [
  {
    id: "ashen",
    title: "Ashen Vale",
    coverFile: null,
    backdropFile: null,
    heroFile: null,
    logoFile: null,
    accent: "#d9a441",
    totalSec: 0,
    sessionCount: 0,
    lastPlayed: null,
    addedAt: "2026-01-01T00:00:00Z",
    status: "installed",
    hidden: false,
    tags: [],
    collectionIds: [],
  },
];

describe("useLibrary", () => {
  let coverListener: ((event: CoverUpdated) => void) | undefined;

  beforeEach(() => {
    coverListener = undefined;
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.listGames.mockResolvedValue(games);
    mocks.onScanDone.mockResolvedValue(() => undefined);
    mocks.onCoverUpdated.mockImplementation(
      async (callback: (event: CoverUpdated) => void) => {
        coverListener = callback;
        return () => undefined;
      },
    );
  });

  it("patches a row when a cover update arrives", async () => {
    const { result } = renderHook(() => useLibrary());
    await waitFor(() => expect(result.current.games).toHaveLength(1));
    await waitFor(() => expect(coverListener).toBeDefined());

    act(() =>
      coverListener?.({
        gameId: "ashen",
        coverFile: "C:\\covers\\ashen\\cover.webp",
        backdropFile: null,
        heroFile: null,
        logoFile: null,
        accent: "#a78bfa",
        source: "steam_cdn",
      }),
    );

    expect(result.current.games[0].coverFile).toBe(
      "C:\\covers\\ashen\\cover.webp",
    );
    expect(result.current.games[0].accent).toBe("#a78bfa");
  });
});
