import { RefreshCw } from "lucide-react";
import { useState } from "react";

import { api } from "../api/client";
import { errorMessage } from "../lib/errors";
import { useToasts } from "../hooks/useToasts";
import { Button } from "./Button";

export function Topbar() {
  const [scanning, setScanning] = useState(false);
  const { push } = useToasts();

  async function scan() {
    setScanning(true);
    try {
      await api.scanLibrary();
      push("info", "Сканирование запущено");
    } catch (error) {
      push("error", errorMessage(error));
    } finally {
      setScanning(false);
    }
  }

  return (
    <header className="topbar">
      <div className="topbar__title">Локальная библиотека</div>
      <div className="topbar__spacer" />
      <Button variant="ghost" onClick={scan} disabled={scanning}>
        <RefreshCw size={15} className={scanning ? "spin" : undefined} />
        {scanning ? "Сканирую" : "Сканировать"}
      </Button>
      <div className="avatar" title="Локальный профиль">
        ЛБ
      </div>
    </header>
  );
}
