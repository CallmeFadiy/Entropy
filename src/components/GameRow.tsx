import { ChevronRight } from "lucide-react";

import type { GameCard as GameCardDto } from "../api/types";
import { toAssetUrl } from "../api/client";
import { formatDuration, formatShortDate } from "../lib/format";
import { initials } from "../lib/initials";

interface GameRowProps {
  game: GameCardDto;
  onOpen: () => void;
}

export function GameRow({ game, onOpen }: GameRowProps) {
  const cover = toAssetUrl(game.coverFile);
  const accent = game.accent ?? "#a78bfa";
  const missing = game.status === "missing";

  return (
    <button
      type="button"
      className={`game-row${missing ? " is-missing" : ""}`}
      data-testid="game-row"
      data-status={game.status}
      onClick={onOpen}
    >
      <span
        className="game-row__thumb"
        data-initials={initials(game.title)}
        data-cover={cover ? "image" : "placeholder"}
        style={
          cover
            ? {
                backgroundImage: `linear-gradient(180deg, rgba(5,4,12,.05), rgba(5,4,12,.55)), url("${cover}")`,
                backgroundSize: "cover",
                backgroundPosition: "center",
              }
            : {
                backgroundImage: `linear-gradient(150deg, ${accent}66, #120d20 78%)`,
              }
        }
      />
      <span className="game-row__main">
        <span className="game-row__title">{game.title}</span>
        <span className="game-row__meta">
          {formatDuration(game.totalSec)} · {formatShortDate(game.lastPlayed)}
        </span>
      </span>
      <span className={`game-row__tag${missing ? " is-missing" : ""}`}>
        {missing ? "MISSING" : "ON DISK"}
      </span>
      <ChevronRight className="game-row__chevron" size={14} />
    </button>
  );
}
