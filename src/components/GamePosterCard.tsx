import { Play } from "lucide-react";

import type { GameCard as GameCardDto } from "../api/types";
import { toAssetUrl } from "../api/client";
import { formatDuration, formatShortDate } from "../lib/format";
import { initials } from "../lib/initials";

interface GamePosterCardProps {
  game: GameCardDto;
  onOpen: () => void;
}

export function GamePosterCard({ game, onOpen }: GamePosterCardProps) {
  const cover = toAssetUrl(game.coverFile);
  const accent = game.accent ?? "#a78bfa";
  const missing = game.status === "missing";
  const badge = game.hidden ? "HIDDEN" : missing ? "MISSING" : "ON DISK";

  return (
    <button
      type="button"
      className={`game-tile${missing ? " is-missing" : ""}${game.hidden ? " is-hidden" : ""}`}
      data-testid="game-card"
      data-status={game.status}
      data-hidden={game.hidden ? "true" : "false"}
      onClick={onOpen}
    >
      <span
        className="game-tile__cover"
        data-initials={initials(game.title)}
        data-cover={cover ? "image" : "placeholder"}
        style={
          cover
            ? {
                backgroundImage: `linear-gradient(180deg, rgba(5,4,12,.04), rgba(5,4,12,.46)), url("${cover}")`,
                backgroundSize: "cover",
                backgroundPosition: "center",
              }
            : {
                backgroundImage: `linear-gradient(150deg, ${accent}66, #120d20 78%)`,
              }
        }
      >
        <span
          className={`game-tile__badge${missing ? " is-missing" : ""}${game.hidden ? " is-hidden" : ""}`}
        >
          {badge}
        </span>
        {missing ? null : (
          <span className="game-tile__play" aria-hidden="true">
            <Play size={14} fill="currentColor" />
          </span>
        )}
      </span>
      <span className="game-tile__title">{game.title}</span>
      <span className="game-tile__meta">
        {formatDuration(game.totalSec)} · {formatShortDate(game.lastPlayed)}
      </span>
    </button>
  );
}
