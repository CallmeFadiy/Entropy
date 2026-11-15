import { describe, expect, it } from "vitest";

import type { GameCard } from "../api/types";
import { groupGames, searchGames, sortGames } from "./library";

function card(title: string, status: GameCard["status"], totalSec: number): GameCard {
  return {
    id: title,
    title,
    coverFile: null,
    accent: null,
    totalSec,
    sessionCount: 1,
    lastPlayed: null,
    addedAt: "2026-01-01T00:00:00Z",
    status,
  };
}

const games: GameCard[] = [
  card("Стальная Тень", "missing", 65_880),
  card("Ashen Vale", "installed", 153_720),
  card("Neon Drift", "installed", 40_320),
];

describe("library grouping", () => {
  it("puts installed games before missing games", () => {
    const grouped = groupGames(games, "title");
    expect(grouped.installed.map((game) => game.title)).toEqual([
      "Ashen Vale",
      "Neon Drift",
    ]);
    expect(grouped.missing.map((game) => game.title)).toEqual(["Стальная Тень"]);
  });

  it("keeps needsChoice in the installed group", () => {
    const grouped = groupGames([card("Anomaly", "needsChoice", 0)], "title");
    expect(grouped.installed).toHaveLength(1);
    expect(grouped.missing).toHaveLength(0);
  });

  it("searches Cyrillic case-insensitively", () => {
    expect(searchGames(games, "тень").map((game) => game.title)).toEqual([
      "Стальная Тень",
    ]);
  });

  it("sorts Russian titles with a collator", () => {
    expect(sortGames(games, "title").map((game) => game.title)).toEqual([
      "Стальная Тень",
      "Ashen Vale",
      "Neon Drift",
    ]);
  });
});
