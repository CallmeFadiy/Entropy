import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { GamePage, GameSizeEvent } from "../api/types";
import { useGame } from "./useGame";

const mocks = vi.hoisted(() => ({
  getGame: vi.fn(),
  onGameSize: vi.fn(),
  onCoverUpdated: vi.fn(),
  refreshInstallSize: vi.fn(),
}));

vi.mock("../api/client", () => ({ api: mocks }));

function page(bytes: number | null): GamePage {
  return {
    game: {
      id: "ashen",
      title: "Ashen Vale",
      description: "",
      notes: "",
      developer: null,
      releaseYear: null,
      tags: [],
      coverFile: null,
      backdropFile: null,
      heroFile: null,
      logoFile: null,
      accent: null,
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
      status: "installed",
      candidates: [],
      manualFields: [],
      exeSize: 1,
      installSizeBytes: bytes,
      version: null,
    },
    stats: { totalSec: 0, sessionCount: 0, lastPlayed: null },
    sessions: [],
    needsChoice: false,
    collections: [],
  };
}

function renderUseGame() {
  return renderHook(() => useGame("ashen"));
}

describe("useGame", () => {
  let listener: ((event: GameSizeEvent) => void) | undefined;
  let coverListener:
    | ((event: import("../api/types").CoverUpdated) => void)
    | undefined;

  beforeEach(() => {
    listener = undefined;
    coverListener = undefined;
    Object.values(mocks).forEach((mock) => mock.mockReset());
    mocks.getGame.mockResolvedValue(page(null));
    mocks.onGameSize.mockImplementation(
      async (callback: (event: GameSizeEvent) => void) => {
        listener = callback;
        return () => undefined;
      },
    );
    mocks.onCoverUpdated.mockImplementation(
      async (callback: (event: import("../api/types").CoverUpdated) => void) => {
        coverListener = callback;
        return () => undefined;
      },
    );
  });

  it("updates the installation size from a game:size event", async () => {
    const { result } = renderUseGame();
    await waitFor(() => expect(result.current.page).not.toBeNull());
    await waitFor(() => expect(listener).toBeDefined());

    act(() => listener?.({ gameId: "ashen", bytes: 19_756_849_561 }));

    expect(result.current.page?.installation?.installSizeBytes).toBe(
      19_756_849_561,
    );
  });

  it("ignores a game:size event for another game", async () => {
    const { result } = renderUseGame();
    await waitFor(() => expect(result.current.page).not.toBeNull());
    await waitFor(() => expect(listener).toBeDefined());

    act(() => listener?.({ gameId: "other", bytes: 42 }));

    expect(result.current.page?.installation?.installSizeBytes).toBeNull();
  });

  it("reloads when the open game gets a new cover", async () => {
    const { result } = renderUseGame();
    await waitFor(() => expect(result.current.page).not.toBeNull());
    await waitFor(() => expect(coverListener).toBeDefined());
    const calls = mocks.getGame.mock.calls.length;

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

    await waitFor(() =>
      expect(mocks.getGame.mock.calls.length).toBeGreaterThan(calls),
    );
  });
});
