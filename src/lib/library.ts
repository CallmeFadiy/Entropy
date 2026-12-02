import type { GameCard } from "../api/types";

export type Sort = "title" | "lastPlayed" | "totalSec" | "added";

const collator = new Intl.Collator("ru", { numeric: true, sensitivity: "base" });

export function searchGames(
  games: GameCard[],
  query: string,
  collectionNames: Record<string, string> = {},
): GameCard[] {
  const needle = query.trim().toLocaleLowerCase("ru");
  if (!needle) return games;
  return games.filter((game) => {
    if (game.title.toLocaleLowerCase("ru").includes(needle)) return true;
    if (
      game.tags.some((tag) => tag.toLocaleLowerCase("ru").includes(needle))
    ) {
      return true;
    }
    return game.collectionIds.some((id) =>
      (collectionNames[id] ?? "").toLocaleLowerCase("ru").includes(needle),
    );
  });
}

export function sortGames(games: GameCard[], sort: Sort): GameCard[] {
  const copy = [...games];
  switch (sort) {
    case "lastPlayed":
      return copy.sort((left, right) => {
        const leftTime = left.lastPlayed
          ? new Date(left.lastPlayed).getTime()
          : Number.NEGATIVE_INFINITY;
        const rightTime = right.lastPlayed
          ? new Date(right.lastPlayed).getTime()
          : Number.NEGATIVE_INFINITY;
        return rightTime - leftTime;
      });
    case "totalSec":
      return copy.sort((left, right) => right.totalSec - left.totalSec);
    case "added":
      return copy.sort(
        (left, right) =>
          new Date(right.addedAt).getTime() - new Date(left.addedAt).getTime(),
      );
    default:
      return copy.sort((left, right) => collator.compare(left.title, right.title));
  }
}

export function groupGames(games: GameCard[], sort: Sort) {
  const sorted = sortGames(games, sort);
  return {
    installed: sorted.filter((game) => game.status !== "missing"),
    missing: sorted.filter((game) => game.status === "missing"),
  };
}

export function groupGamesWithHidden(
  games: GameCard[],
  showHidden: boolean,
  sort: Sort,
) {
  const visible = showHidden ? games : games.filter((game) => !game.hidden);
  const regular = visible.filter((game) => !game.hidden);
  return {
    ...groupGames(regular, sort),
    hidden: sortGames(
      visible.filter((game) => game.hidden),
      sort,
    ),
  };
}
