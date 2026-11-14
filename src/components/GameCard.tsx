import { Play } from "lucide-react";

import type { GameCard as GameCardDto } from "../api/types";
import { formatDuration, formatShortDate } from "../lib/format";
import { initials } from "../lib/initials";
import { toAssetUrl } from "../api/client";

interface GameCardProps {
  game: GameCardDto;
  onOpen: () => void;
  onFavorite: () => void;
}

export function GameCard({ game, onOpen, onFavorite }: GameCardProps) {
  const cover = toAssetUrl(game.coverFile);
  const accent = game.accent ?? "#d9a441";
  const missing = game.status === "missing";

  return (
    <article
      className={`game-card${missing ? " is-missing" : ""}`}
      role="button"
      tabIndex={0}
      data-testid="game-card"
      onClick={onOpen}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onOpen();
        }
      }}
    >
      <div
        className="game-card__cover"
        data-initials={initials(game.title)}
        data-cover={cover ? "image" : "placeholder"}
        style={
          cover
            ? {
                backgroundImage: `linear-gradient(180deg, rgba(0,0,0,.05), rgba(0,0,0,.55)), url("${cover}")`,
                backgroundSize: "cover",
                backgroundPosition: "center",
              }
            : {
                backgroundImage: `radial-gradient(120% 80% at 20% 0%, ${accent}55, transparent 55%), linear-gradient(155deg, ${accent}33, #0b0c0f 75%)`,
              }
        }
      >
        {missing ? (
          <span className="game-card__badge game-card__badge--missing">
            Не найдена
          </span>
        ) : null}
        <button
          className="game-card__favorite"
          aria-label={game.favorite ? "Убрать из избранного" : "В избранное"}
          onClick={(event) => {
            event.stopPropagation();
            onFavorite();
          }}
        >
          {game.favorite ? "★" : "☆"}
        </button>
        <span className="game-card__play">
          <Play size={13} fill="currentColor" />
        </span>
      </div>
      <div className="game-card__title">{game.title}</div>
      <div className="game-card__meta">
        {formatDuration(game.totalSec)} · {formatShortDate(game.lastPlayed)}
      </div>
    </article>
  );
}
