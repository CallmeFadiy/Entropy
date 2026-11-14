import type { SessionDto } from "../api/types";
import { formatDateTime, formatDuration } from "../lib/format";

export function SessionsTable({ sessions }: { sessions: SessionDto[] }) {
  if (!sessions.length) {
    return <p className="muted">Пока нет ни одной сессии.</p>;
  }

  return (
    <table className="sessions">
      <thead>
        <tr>
          <th>Дата</th>
          <th>Длительность</th>
          <th>Выход</th>
        </tr>
      </thead>
      <tbody>
        {sessions.map((session) => (
          <tr key={session.id}>
            <td>{formatDateTime(session.startedAt)}</td>
            <td>{formatDuration(session.durationSec)}</td>
            <td>
              {session.status === "ended" ? (
                <span className="session-ok">штатно</span>
              ) : session.status === "crashed" ? (
                <span className="session-bad">краш</span>
              ) : session.status === "interrupted" ? (
                <span className="session-bad">прервано</span>
              ) : (
                <span className="session-bad">
                  {session.exitCode !== null
                    ? `код ${session.exitCode}`
                    : "ошибка"}
                </span>
              )}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
