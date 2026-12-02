import { Plus, Search } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";

import { api, toAssetUrl } from "../api/client";
import type { Collection, GameCard as GameCardDto } from "../api/types";
import { EmptyState } from "../components/EmptyState";
import { GamePosterCard } from "../components/GamePosterCard";
import { useLibrary } from "../hooks/useLibrary";
import { formatDuration, formatShortDate } from "../lib/format";
import {
  groupGamesWithHidden,
  searchGames,
  sortGames,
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
  const [collections, setCollections] = useState<Collection[]>([]);
  const [params, setParams] = useSearchParams();
  const navigate = useNavigate();

  useEffect(() => {
    let alive = true;
    void Promise.all([api.getSettings(), api.listCollections()])
      .then(([settings, loadedCollections]) => {
        if (!alive) return;
        setShowHidden(settings.showHidden);
        setCollections(loadedCollections);
      })
      .catch(() => {
        // Hidden games stay hidden if settings cannot be read.
      });
    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    const query = params.get("q");
    if (query !== null) setSearch(query);
  }, [params]);

  const sort = (sorts.some((item) => item.value === params.get("sort"))
    ? params.get("sort")
    : "title") as Sort;
  const collectionFilter = params.get("collection");
  const tagFilter = params.get("tag");
  const onlyInstalled = params.get("only") === "installed";

  const collectionName = collections.find(
    (collection) => collection.id === collectionFilter,
  )?.name;
  const collectionNames = useMemo(
    () =>
      Object.fromEntries(
        collections.map((collection) => [collection.id, collection.name]),
      ),
    [collections],
  );

  const filteredGames = useMemo(() => {
    let result = games.filter((game) => showHidden || !game.hidden);
    if (params.get("hidden") === "1") {
      result = result.filter((game) => game.hidden);
    }
    if (onlyInstalled) {
      result = result.filter((game) => game.status !== "missing");
    }
    if (collectionFilter) {
      result = result.filter((game) =>
        game.collectionIds.includes(collectionFilter),
      );
    }
    if (tagFilter) {
      result = result.filter((game) =>
        game.tags.some(
          (tag) => tag.toLocaleLowerCase("ru") === tagFilter.toLocaleLowerCase("ru"),
        ),
      );
    }
    return searchGames(result, search, collectionNames);
  }, [
    games,
    showHidden,
    collectionFilter,
    tagFilter,
    onlyInstalled,
    search,
    collectionNames,
    params,
  ]);

  const grouped = useMemo(
    () => groupGamesWithHidden(filteredGames, showHidden, sort),
    [filteredGames, showHidden, sort],
  );
  const visibleCount =
    grouped.installed.length + grouped.missing.length + grouped.hidden.length;
  const hiddenCount = games.filter((game) => game.hidden).length;
  const visibleGames = games.filter((game) => showHidden || !game.hidden);
  const allHidden = hiddenCount > 0 && games.every((game) => game.hidden);
  const hiddenHint = hiddenCount > 0 && !showHidden && !search.trim();

  const recent = sortGames(
    games.filter(
      (game) =>
        game.status !== "missing" && (showHidden || !game.hidden),
    ),
    "lastPlayed",
  );
  const featured = recent[0] ?? null;
  const continueGames = recent
    .filter((game) => game.id !== featured?.id)
    .slice(0, 4);
  const collectionCards = collections.map((collection) => ({
    ...collection,
    game: games.find((game) => game.collectionIds.includes(collection.id)),
  }));

  const filterLabel =
    collectionName ?? tagFilter ?? (onlyInstalled ? "Установленные" : null);
  const heroFile =
    featured?.heroFile ?? featured?.backdropFile ?? featured?.coverFile ?? null;
  const hero = toAssetUrl(heroFile);

  return (
    <section className="library" data-testid="library">
      <div className="library__topline">
        <div>
          <div className="library__eyebrow">LOCAL LIBRARY // {visibleGames.length} GAMES</div>
          <h2>Библиотека</h2>
        </div>
        <div className="library__tools">
          <label className="search search--library">
            <Search size={15} strokeWidth={1.9} />
            <input
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="Поиск по названию, тегу или коллекции"
              aria-label="Поиск по библиотеке"
            />
          </label>
          <select
            className="select"
            value={sort}
            onChange={(event) => {
              const next = new URLSearchParams(params);
              if (event.target.value === "title") next.delete("sort");
              else next.set("sort", event.target.value);
              setParams(next, { replace: true });
            }}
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
      ) : games.length === 0 ? (
        <EmptyState
          title="Игр пока нет"
          description="Выберите папку в настройках — Entropy найдёт игры сама."
          action={
            <button className="btn btn--ghost" onClick={() => navigate("/settings")}>
              Открыть настройки
            </button>
          }
        />
      ) : (
        <>
          <div className="feature-split">
            {featured && hero ? (
              <article
                className="feature-panel"
                style={{
                  backgroundImage: `linear-gradient(180deg, rgba(6,5,12,.05), rgba(6,5,12,.92)), url("${hero}")`,
                }}
              >
                <div className="feature-panel__copy">
                  <div className="feature-panel__kicker">
                    ПРОДОЛЖИТЬ · {formatDuration(featured.totalSec)} ·{" "}
                    {featured.lastPlayed
                      ? formatShortDate(featured.lastPlayed)
                      : "не запускалась"}
                  </div>
                  {featured.logoFile ? (
                    <img
                      className="feature-panel__logo"
                      src={toAssetUrl(featured.logoFile) ?? undefined}
                      alt={featured.title}
                    />
                  ) : (
                    <h1>{featured.title}</h1>
                  )}
                  <p>
                    {featured.tags.length
                      ? featured.tags.join(" · ")
                      : "Локальная игра из вашей библиотеки"}
                  </p>
                  <div className="feature-panel__actions">
                    <button
                      className="btn btn--primary"
                      onClick={() => navigate(`/game/${featured.id}`)}
                    >
                      Играть
                    </button>
                    <button
                      className="btn btn--ghost"
                      onClick={() => navigate(`/game/${featured.id}`)}
                    >
                      Страница игры
                    </button>
                  </div>
                </div>
              </article>
            ) : (
              <div className="feature-panel feature-panel--empty">
                <p>Добавьте установленную игру — она появится здесь.</p>
              </div>
            )}

            <aside className="continue-panel">
              <div className="continue-panel__head">
                <span>Продолжить</span>
                <b>{String(continueGames.length).padStart(2, "0")}</b>
              </div>
              {continueGames.map((game) => (
                <Link
                  key={game.id}
                  to={`/game/${game.id}`}
                  className="continue-row"
                >
                  <img
                    src={toAssetUrl(game.coverFile ?? game.heroFile) ?? undefined}
                    alt=""
                  />
                  <span className="continue-row__copy">
                    <b>{game.title}</b>
                    <small>
                      {formatDuration(game.totalSec)} ·{" "}
                      {game.lastPlayed
                        ? formatShortDate(game.lastPlayed)
                        : "не запускалась"}
                    </small>
                  </span>
                  <span className="continue-row__play">▶</span>
                </Link>
              ))}
              <Link to="/" className="continue-panel__all" onClick={() => setSearch("")}>
                ВСЯ БИБЛИОТЕКА →
              </Link>
            </aside>
          </div>

          <div className="quick">
            <button
              className={`chip${sort === "lastPlayed" && !onlyInstalled && !collectionFilter && !tagFilter ? " active" : ""}`}
              onClick={() =>
                setParams(new URLSearchParams({ sort: "lastPlayed" }), {
                  replace: true,
                })
              }
            >
              Недавние
            </button>
            <button
              className={`chip${onlyInstalled && !collectionFilter && !tagFilter ? " active" : ""}`}
              onClick={() =>
                setParams(new URLSearchParams({ only: "installed" }), {
                  replace: true,
                })
              }
            >
              Установлены
            </button>
            <button
              className="chip"
              onClick={() => navigate("/collections")}
            >
              Коллекции
            </button>
            {showHidden ? (
              <button
                className={`chip${params.get("hidden") === "1" ? " active" : ""}`}
                onClick={() =>
                  setParams(
                    params.get("hidden") === "1"
                      ? new URLSearchParams()
                      : new URLSearchParams({ hidden: "1" }),
                    { replace: true },
                  )
                }
              >
                Скрытые
              </button>
            ) : null}
            <span className="quick__grow" />
            <span className="steamgriddb-state">
              <span className="steamgriddb-state__dot" />
              SteamGridDB · opt-in
            </span>
          </div>

          <section className="collection-strip">
            <div className="collection-strip__head">
              <h3>Коллекции</h3>
              <Link to="/collections">Настроить →</Link>
            </div>
            <div className="collection-strip__cards">
              {collectionCards.slice(0, 3).map((collection) => (
                <button
                  key={collection.id}
                  className="collection-tile"
                  onClick={() =>
                    setParams(new URLSearchParams({ collection: collection.id }), {
                      replace: true,
                    })
                  }
                  style={
                    collection.game?.coverFile
                      ? {
                          backgroundImage: `linear-gradient(90deg, rgba(7,5,13,.94), rgba(7,5,13,.25)), url("${toAssetUrl(collection.game.coverFile)}")`,
                        }
                      : undefined
                  }
                >
                  <span className="collection-tile__copy">
                    <b>{collection.name}</b>
                    <small>{collection.count} игр · ваша подборка</small>
                  </span>
                  <span className="collection-tile__count">
                    {String(collection.count).padStart(2, "0")}
                  </span>
                </button>
              ))}
              <button
                className="collection-tile collection-tile--new"
                onClick={() => navigate("/collections")}
              >
                <Plus size={16} />
                <span>Новая коллекция</span>
              </button>
            </div>
          </section>

          {filterLabel ? (
            <div className="filter-banner">
              <span>
                Фильтр: <b>{filterLabel}</b>
              </span>
              <button
                onClick={() => setParams(new URLSearchParams(), { replace: true })}
              >
                Сбросить
              </button>
            </div>
          ) : null}

          {visibleCount === 0 ? (
            <EmptyState
              title={allHidden && !showHidden ? "Все игры скрыты" : "Ничего не найдено"}
              description={
                allHidden && !showHidden
                  ? "Включите «Показать скрытые игры» в настройках."
                  : "Попробуйте изменить запрос или фильтр."
              }
              action={
                allHidden && !showHidden ? (
                  <button
                    className="btn btn--ghost"
                    onClick={() => navigate("/settings")}
                  >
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
              Скрыто игр: {hiddenCount}. Включите «Показать скрытые игры» в
              настройках, чтобы увидеть их.
            </div>
          ) : null}
        </>
      )}
    </section>
  );
}
