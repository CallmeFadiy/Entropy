import { Search } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

import { api } from "../api/client";
import type { GameCard as GameCardDto } from "../api/types";
import { EmptyState } from "../components/EmptyState";
import { GamePosterCard } from "../components/GamePosterCard";
import { useLibrary } from "../hooks/useLibrary";
import { formatDuration } from "../lib/format";
import {
  groupGamesWithHidden,
  searchGames,
  type Sort,
} from "../lib/library";

const sorts: Array<{ value: Sort; label: string }> = [
  { value: "title", label: "По названию" },
  { value: "lastPlayed", label: "По последнему запуску" },
  { value: "totalSec", label: "По времени в игре" },
  { value: "added", label: "По дате добавления" },
];

function GameGroup({
  label,
  games,
  onOpen,
}: {
  label: string;
  games: GameCardDto[];
  onOpen: (id: string) => void;
}) {
  if (games.length === 0) return null;
  return (
    <section className="game-group">
      <div className="game-group__head">
        <span>{label}</span>
        <span className="game-group__count">
          {String(games.length).padStart(2, "0")}
        </span>
        <span className="game-group__line" />
      </div>
      <div className="game-grid">
        {games.map((game) => (
          <GamePosterCard
            key={game.id}
            game={game}
            onOpen={() => onOpen(game.id)}
          />
        ))}
      </div>
    </section>
  );
}

export function LibraryPage() {
  const { games, loading, error } = useLibrary();
  const [search, setSearch] = useState("");
  const [showHidden, setShowHidden] = useState(false);
  const [params, setParams] = useSearchParams();
  const navigate = useNavigate();

  useEffect(() => {
    let alive = true;
    void api
      .getSettings()
      .then((settings) => {
        if (alive) setShowHidden(settings.showHidden);
      })
      .catch(() => {
        // Hidden games stay hidden if settings cannot be read.
      });
    return () => {
      alive = false;
    };
  }, []);

  const sort = (sorts.some((item) => item.value === params.get("sort"))
    ? params.get("sort")
    : "title") as Sort;

  const grouped = useMemo(
    () => groupGamesWithHidden(searchGames(games, search), showHidden, sort),
    [games, search, showHidden, sort],
  );
  const visibleCount =
    grouped.installed.length + grouped.missing.length + grouped.hidden.length;
  const installed = games.filter(
    (game) => !game.hidden && game.status !== "missing",
  ).length;
  const hiddenCount = games.filter((game) => game.hidden).length;
  const visibleGames = games.filter((game) => showHidden || !game.hidden);
  const allHidden = hiddenCount > 0 && games.every((game) => game.hidden);
  const hiddenHint = hiddenCount > 0 && !showHidden && !search.trim();

  function setSort(value: string) {
    const next = new URLSearchParams(params);
    if (value === "title") next.delete("sort");
    else next.set("sort", value);
    setParams(next, { replace: true });
  }

  return (
    <section className="library" data-testid="library">
      <div className="library__head">
        <div>
          <div className="library__eyebrow">// INDEX</div>
          <h2>Игры</h2>
          <div className="library__meta">
            {visibleGames.length} записей · {installed} на диске
            {visibleGames.length
              ? ` · ${formatDuration(
                  visibleGames.reduce((sum, game) => sum + game.totalSec, 0),
                )} всего`
              : ""}
            {showHidden && hiddenCount ? ` · ${hiddenCount} скрыто` : ""}
          </div>
        </div>
        <div className="library__tools">
          <label className="search search--library">
            <Search size={15} strokeWidth={1.9} />
            <input
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="filter --query"
              aria-label="Поиск по библиотеке"
            />
          </label>
          <select
            className="select"
            value={sort}
            onChange={(event) => setSort(event.target.value)}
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

      {error ? <div className="form-error">{error}</div> : null}

      {loading ? (
        <div className="library__loading">Индексирую библиотеку…</div>
      ) : visibleCount === 0 ? (
        <EmptyState
          title={
            allHidden && !showHidden
              ? "Все игры скрыты"
              : games.length
                ? "Ничего не найдено"
                : "Игр пока нет"
          }
          description={
            allHidden && !showHidden
              ? "Скрытые игры не показываются в библиотеке. Включите «Показать скрытые игры» в настройках."
              : games.length
                ? "Попробуйте изменить запрос."
                : "Выберите папку в настройках — Entropy найдёт игры сама."
          }
          action={
            !games.length || (allHidden && !showHidden) ? (
              <button className="btn btn--ghost" onClick={() => navigate("/settings")}>
                Открыть настройки
              </button>
            ) : null
          }
        />
      ) : (
        <div className="game-groups">
          <GameGroup
            label="Установлены"
            games={grouped.installed}
            onOpen={(id) => navigate(`/game/${id}`)}
          />
          <GameGroup
            label="Не найдены"
            games={grouped.missing}
            onOpen={(id) => navigate(`/game/${id}`)}
          />
          {showHidden && grouped.hidden.length ? (
            <GameGroup
              label="Скрытые"
              games={grouped.hidden}
              onOpen={(id) => navigate(`/game/${id}`)}
            />
          ) : null}
        </div>
      )}

      {hiddenHint && visibleCount > 0 ? (
        <div className="library__hint">
          Скрыто игр: {hiddenCount}. Включите «Показать скрытые игры» в настройках,
          чтобы увидеть их.
        </div>
      ) : null}
    </section>
  );
}
