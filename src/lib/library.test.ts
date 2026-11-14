import { describe, expect, it } from "vitest";

import type { GameCard } from "../api/types";
import { filterGames, searchGames, sortGames } from "./library";

const collator = new Intl.Collator("ru", { numeric: true, sensitivity: "base" });

export type Filter = "all" | "installed" | "missing" | "favorites";
export type Sort = "title" | "lastPlayed" | "totalSec" | "added";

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
    favorite: false,
  };
}

const games: GameCard[] = [
  card("Стальная Тень", "missing", 65_880),
  card("Ashen Vale", "installed", 153_720),
  card("Neon Drift", "installed", 40_320),
];

describe("library filters", () => {
  it("filters missing games", () => {
    expect(filterGames(games, "missing").map((game) => game.title)).toEqual([
      "Стальная Тень",
    ]);
  });

  it("filters favorites", () => {
    const favorite = { ...games[0], favorite: true };
    expect(
      filterGames([favorite, games[1]], "favorites").map((game) => game.title),
    ).toEqual(["Стальная Тень"]);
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
