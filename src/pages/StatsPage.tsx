import { BarChart3 } from "lucide-react";
import { useState } from "react";

import { EmptyState } from "../components/EmptyState";
import { useStats } from "../hooks/useStats";
import { formatDateTime, formatDuration } from "../lib/format";

export function StatsPage() {
  const [period, setPeriod] = useState<"all" | "30">("all");
  const { stats, loading, error } = useStats(period === "30" ? 30 : null);

  if (loading && !stats) {
    return <div className="game-loading">Считаю статистику…</div>;
  }

  if (error) {
    return <div className="form-error">{error}</div>;
  }

  if (!stats || stats.sessionCount === 0) {
    return (
      <section className="stats-page" data-testid="stats-page">
        <div className="page-title">
          <h2>Статистика</h2>
        </div>
        <EmptyState
          icon={<BarChart3 size={22} />}
          title="Пока нет ни одной сессии"
          description="Запустите игру — время появится здесь."
        />
      </section>
    );
  }

  const maxTop = Math.max(1, ...stats.top.map((game) => game.totalSec));

  return (
    <section className="stats-page" data-testid="stats-page">
      <div className="page-title page-title--row">
        <div>
          <h2>Статистика</h2>
          <p>Время, сессии и любимые игры — всё локально.</p>
        </div>
        <div className="segmented" role="group" aria-label="Период">
          <button
            className={`seg${period === "all" ? " is-active" : ""}`}
            onClick={() => setPeriod("all")}
          >
            Всё время
          </button>
          <button
            className={`seg${period === "30" ? " is-active" : ""}`}
            onClick={() => setPeriod("30")}
          >
            30 дней
          </button>
        </div>
      </div>

      <div className="summary">
        <div className="summary__item">
          <b>{formatDuration(stats.totalSec)}</b>
          <span>всего в играх</span>
        </div>
        <div className="summary__item">
          <b>{stats.gamesPlayed}</b>
          <span>игр с сессиями</span>
        </div>
        <div className="summary__item">
          <b>{stats.sessionCount}</b>
          <span>сессий</span>
        </div>
        <div className="summary__item">
          <b>{formatDuration(stats.averageSec)}</b>
          <span>средняя сессия</span>
        </div>
      </div>

      <div className="stats-grid">
        <section className="panel">
          <h3>Топ игр по времени</h3>
          <div className="top-games">
            {stats.top.map((game) => (
              <div className="top-game" key={game.id}>
                <div className="top-game__row">
                  <span>{game.title}</span>
                  <b>{formatDuration(game.totalSec)}</b>
                </div>
                <div className="bar">
                  <div
                    className="bar__fill"
                    style={{ width: `${(game.totalSec / maxTop) * 100}%` }}
                  />
                </div>
              </div>
            ))}
          </div>
        </section>

        <section className="panel">
          <h3>Последние сессии</h3>
          <table className="sessions">
            <thead>
              <tr>
                <th>Игра</th>
                <th>Дата</th>
                <th>Время</th>
              </tr>
            </thead>
            <tbody>
              {stats.recent.map((session) => (
                <tr key={`${session.gameId}-${session.startedAt}`}>
                  <td>{session.gameTitle}</td>
                  <td>{formatDateTime(session.startedAt)}</td>
                  <td>{formatDuration(session.durationSec)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      </div>
    </section>
  );
}
