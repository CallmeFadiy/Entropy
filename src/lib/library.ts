import type { GameCard } from "../api/types";

export type Filter = "all" | "installed" | "missing" | "favorites";
export type Sort = "title" | "lastPlayed" | "totalSec" | "added";

const collator = new Intl.Collator("ru", { numeric: true, sensitivity: "base" });

export function filterGames(games: GameCard[], filter: Filter): GameCard[] {
  switch (filter) {
    case "installed":
      return games.filter(
        (game) => game.status === "installed" || game.status === "needsChoice",
      );
    case "missing":
      return games.filter((game) => game.status === "missing");
    case "favorites":
      return games.filter((game) => game.favorite);
    default:
      return games;
  }
}

export function searchGames(games: GameCard[], query: string): GameCard[] {
  const needle = query.trim().toLocaleLowerCase("ru");
  if (!needle) return games;
  return games.filter((game) =>
    game.title.toLocaleLowerCase("ru").includes(needle),
  );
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
