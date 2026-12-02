import { describe, expect, it } from "vitest";

import type { GameCard } from "../api/types";
import {
  groupGames,
  groupGamesWithHidden,
  searchGames,
  sortGames,
} from "./library";

function card(
  title: string,
  status: GameCard["status"],
  totalSec: number,
  hidden = false,
): GameCard {
  return {
    id: title,
    title,
    coverFile: null,
    backdropFile: null,
    heroFile: null,
    logoFile: null,
    accent: null,
    totalSec,
    sessionCount: 1,
    lastPlayed: null,
    addedAt: "2026-01-01T00:00:00Z",
    status,
    hidden,
    tags: [],
    collectionIds: [],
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

  it("searches tags and collection names", () => {
    const searchable: GameCard[] = [
      { ...card("Ashen Vale", "installed", 10), tags: ["RPG"] },
      {
        ...card("Neon Drift", "installed", 10),
        collectionIds: ["c1"],
      },
    ];
    expect(searchGames(searchable, "rpg").map((game) => game.title)).toEqual([
      "Ashen Vale",
    ]);
    expect(
      searchGames(searchable, "вечер", { c1: "На вечер" }).map(
        (game) => game.title,
      ),
    ).toEqual(["Neon Drift"]);
  });

  it("sorts Russian titles with a collator", () => {
    expect(sortGames(games, "title").map((game) => game.title)).toEqual([
      "Стальная Тень",
      "Ashen Vale",
      "Neon Drift",
    ]);
  });

  it("removes hidden games when the setting is off", () => {
    const withHidden = [...games, card("Скрытая", "installed", 10, true)];
    const grouped = groupGamesWithHidden(withHidden, false, "title");
    expect(grouped.hidden).toHaveLength(0);
    expect([
      ...grouped.installed,
      ...grouped.missing,
    ].map((game) => game.title)).not.toContain("Скрытая");
  });

  it("shows hidden games as a separate group when the setting is on", () => {
    const withHidden = [...games, card("Скрытая", "installed", 10, true)];
    const grouped = groupGamesWithHidden(withHidden, true, "title");
    expect(grouped.hidden.map((game) => game.title)).toEqual(["Скрытая"]);
    expect(grouped.installed.map((game) => game.title)).toEqual([
      "Ashen Vale",
      "Neon Drift",
    ]);
  });

  it("keeps hidden missing games in the hidden group only", () => {
    const withHidden = [card("Пропавшая", "missing", 5, true)];
    const grouped = groupGamesWithHidden(withHidden, true, "title");
    expect(grouped.hidden).toHaveLength(1);
    expect(grouped.missing).toHaveLength(0);
  });
});
