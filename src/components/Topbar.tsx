import { RefreshCw, X } from "lucide-react";

import { useScanStatus } from "../hooks/useScanStatus";
import { useToasts } from "../hooks/useToasts";
import { Button } from "./Button";

export function Topbar() {
  const { running, progress, scan, cancel } = useScanStatus();
  const { push } = useToasts();

  async function start() {
    const message = await scan();
    if (message) {
      push("error", message);
    } else {
      push("info", "Сканирование запущено");
    }
  }

  const checked = progress?.checked ?? 0;
  const total = progress?.total ?? null;

  return (
    <header className="topbar">
      <div className="topbar__title">Локальная библиотека</div>
      <div className="topbar__spacer" />
      {running ? (
        <>
          <span className="scan-state" aria-live="polite">
            {total ? `Сканирую ${checked}/${total}` : "Сканирую…"}
          </span>
          <Button variant="ghost" onClick={() => void cancel()}>
            <X size={15} />
            Отмена
          </Button>
        </>
      ) : (
        <Button variant="ghost" onClick={() => void start()}>
          <RefreshCw size={15} />
          Сканировать
        </Button>
      )}
      <div className="avatar" title="Локальный профиль">
        ЛБ
      </div>
    </header>
  );
}
