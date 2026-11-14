import { Search } from "lucide-react";
import { useMemo, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

import { api } from "../api/client";
import type { GameCard as GameCardDto } from "../api/types";
import { EmptyState } from "../components/EmptyState";
import { GameCard } from "../components/GameCard";
import { useToasts } from "../hooks/useToasts";
import { useLibrary } from "../hooks/useLibrary";
import { errorMessage } from "../lib/errors";
import {
  filterGames,
  searchGames,
  sortGames,
  type Filter,
  type Sort,
} from "../lib/library";
import { formatDuration } from "../lib/format";

const filters: Array<{ value: Filter; label: string }> = [
  { value: "all", label: "Все" },
  { value: "installed", label: "На диске" },
  { value: "missing", label: "Не найдены" },
  { value: "favorites", label: "Избранное" },
];

const sorts: Array<{ value: Sort; label: string }> = [
  { value: "title", label: "По названию" },
  { value: "lastPlayed", label: "По последнему запуску" },
  { value: "totalSec", label: "По времени в игре" },
  { value: "added", label: "По дате добавления" },
];

export function LibraryPage() {
  const { games, loading, error, reload } = useLibrary();
  const [search, setSearch] = useState("");
  const [params, setParams] = useSearchParams();
  const navigate = useNavigate();
  const { push } = useToasts();

  const filter = (filters.some((item) => item.value === params.get("filter"))
    ? params.get("filter")
    : "all") as Filter;
  const sort = (sorts.some((item) => item.value === params.get("sort"))
    ? params.get("sort")
    : "title") as Sort;

  const visible = useMemo(
    () => sortGames(searchGames(filterGames(games, filter), search), sort),
    [games, filter, search, sort],
  );

  const installed = games.filter((game) => game.status !== "missing").length;

  function setParam(key: "filter" | "sort", value: string, fallback: string) {
    const next = new URLSearchParams(params);
    if (value === fallback) next.delete(key);
    else next.set(key, value);
    setParams(next, { replace: true });
  }

  async function toggleFavorite(game: GameCardDto) {
    try {
      await api.toggleFavorite(game.id);
      await reload();
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  return (
    <section className="library" data-testid="library">
      <div className="library__head">
        <div>
          <h2>Библиотека</h2>
          <div className="library__meta">
            {games.length} игр · {installed} на диске
            {games.length ? ` · ${formatDuration(
              games.reduce((sum, game) => sum + game.totalSec, 0),
            )} всего` : ""}
          </div>
        </div>
        <div className="library__tools">
          <label className="search search--library">
            <Search size={15} strokeWidth={1.9} />
            <input
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="Поиск по библиотеке"
              aria-label="Поиск по библиотеке"
            />
          </label>
          <select
            className="select"
            value={sort}
            onChange={(event) => setParam("sort", event.target.value, "title")}
            aria-label="Сортировка"
          >
            {sorts.map((item) => (
              <option key={item.value} value={item.value}>
                {item.label}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="library__bar">
        <div className="segmented" role="group" aria-label="Фильтр">
          {filters.map((item) => (
            <button
              key={item.value}
              className={`seg${filter === item.value ? " is-active" : ""}`}
              onClick={() => setParam("filter", item.value, "all")}
            >
              {item.label}
            </button>
          ))}
        </div>
        {error ? <span className="form-error form-error--inline">{error}</span> : null}
      </div>

      {loading ? (
        <div className="library__loading">Загружаю библиотеку…</div>
      ) : visible.length === 0 ? (
        <EmptyState
          title={games.length ? "Ничего не найдено" : "Игр пока нет"}
          description={
            games.length
              ? "Попробуйте изменить поиск или фильтр."
              : "Укажите папку в настройках и запустите сканирование."
          }
          action={
            !games.length ? (
              <button className="btn btn--ghost" onClick={() => navigate("/settings")}>
                Открыть настройки
              </button>
            ) : null
          }
        />
      ) : (
        <div className="grid">
          {visible.map((game) => (
            <GameCard
              key={game.id}
              game={game}
              onOpen={() => navigate(`/game/${game.id}`)}
              onFavorite={() => void toggleFavorite(game)}
            />
          ))}
        </div>
      )}
    </section>
  );
}
