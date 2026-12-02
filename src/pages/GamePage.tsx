import {
  ArrowLeft,
  Eye,
  EyeOff,
  FolderOpen,
  ImagePlus,
  Pencil,
  Play,
  RefreshCw,
  Trash2,
} from "lucide-react";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { useLocation, useNavigate, useParams } from "react-router-dom";

import type { Collection } from "../api/types";
import { api, toAssetUrl } from "../api/client";
import { Button } from "../components/Button";
import { Dialog } from "../components/Dialog";
import { EmptyState } from "../components/EmptyState";
import { SessionsTable } from "../components/SessionsTable";
import { useGame } from "../hooks/useGame";
import { useLaunch } from "../hooks/useLaunch";
import { useToasts } from "../hooks/useToasts";
import { coverSourceLabel } from "../lib/covers";
import { errorMessage } from "../lib/errors";
import {
  formatBytes,
  formatDuration,
  formatShortDate,
} from "../lib/format";
import { initials } from "../lib/initials";

export function GamePage() {
  const { id } = useParams();
  const navigate = useNavigate();
  const location = useLocation();
  const { push } = useToasts();
  const { page, loading, error, reload } = useGame(id ?? "");
  const {
    state: launchState,
    launch,
    launchUntracked,
    elevationRequired,
    dismissElevation,
  } = useLaunch(id ?? "", reload);
  const [editOpen, setEditOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [hideOpen, setHideOpen] = useState(false);
  const [collectionsOpen, setCollectionsOpen] = useState(false);
  const [allCollections, setAllCollections] = useState<Collection[]>([]);
  const [selectedCollections, setSelectedCollections] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [refreshingCover, setRefreshingCover] = useState(false);
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [notes, setNotes] = useState("");
  const [tags, setTags] = useState("");
  const [args, setArgs] = useState("");
  const [workingDir, setWorkingDir] = useState("");
  const sizeRequested = useRef<string | null>(null);
  const autoLaunched = useRef(false);
  const autoLaunch = Boolean(
    (location.state as { autoLaunch?: boolean } | null)?.autoLaunch,
  );

  useEffect(() => {
    const installation = page?.installation;
    if (!installation || installation.installSizeBytes !== null) return;
    const key = `${page.game.id}:${installation.exePath}`;
    if (sizeRequested.current === key) return;
    sizeRequested.current = key;
    void api.refreshInstallSize(page.game.id);
  }, [page]);

  useEffect(() => {
    if (!autoLaunch || !page || autoLaunched.current) return;
    autoLaunched.current = true;
    navigate(location.pathname, { replace: true, state: null });
    void launch();
  }, [autoLaunch, page, launch, navigate, location.pathname]);

  if (loading) {
    return <div className="game-loading">Загружаю страницу…</div>;
  }

  if (error || !page) {
    return (
      <EmptyState
        title="Игра не найдена"
        description={error ?? "Запись отсутствует в библиотеке."}
        action={
          <Button variant="ghost" onClick={() => navigate("/")}>
            Вернуться в библиотеку
          </Button>
        }
      />
    );
  }

  const game = page.game;
  const installation = page.installation;
  const missing = installation?.status === "missing";
  const needsChoice = page.needsChoice;
  const accent = game.accent ?? "#d9a441";
  const cover = toAssetUrl(game.coverFile);
  const hero = toAssetUrl(game.heroFile ?? game.backdropFile ?? game.coverFile);
  const logo = toAssetUrl(game.logoFile);
  const sourceLabel = coverSourceLabel(game.coverSource);
  const coverStyle = cover
    ? {
        backgroundImage: `linear-gradient(180deg, rgba(0,0,0,0.05), rgba(0,0,0,0.55)), url("${cover}")`,
        backgroundSize: "cover",
        backgroundPosition: "center",
      }
    : {
        backgroundImage: `radial-gradient(120% 80% at 20% 0%, ${accent}55, transparent 55%), linear-gradient(155deg, ${accent}33, #0b0c0f 75%)`,
      };
  const heroStyle = hero
    ? {
        backgroundImage: `linear-gradient(180deg, rgba(6,5,12,.12), rgba(6,5,12,.94)), url("${hero}")`,
        backgroundSize: "cover",
        backgroundPosition: "center 34%",
      }
    : coverStyle;

  function openEdit() {
    setTitle(game.title);
    setDescription(game.description);
    setNotes(game.notes);
    setTags(game.tags.join(", "));
    setArgs(installation?.args ?? "");
    setWorkingDir(installation?.workingDir ?? "");
    setEditOpen(true);
  }

  async function saveEdit() {
    setBusy(true);
    try {
      const patch: Parameters<typeof api.updateGame>[1] = {
        title,
        description,
        notes,
        tags: tags
          .split(",")
          .map((tag) => tag.trim())
          .filter(Boolean),
      };
      if (installation && args !== installation.args) {
        patch.args = args;
      }
      if (installation && workingDir !== installation.workingDir) {
        patch.workingDir = workingDir;
      }
      await api.updateGame(game.id, patch);
      setEditOpen(false);
      await reload();
      push("success", "Изменения сохранены");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function pickCover() {
    try {
      const path = await api.pickImage();
      if (!path) return;
      await api.setGameCover(game.id, path);
      await reload();
      push("success", "Обложка обновлена");
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function refreshCover() {
    setRefreshingCover(true);
    try {
      await api.refreshCover(game.id);
      push("info", "Обновление обложки запущено");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setRefreshingCover(false);
    }
  }

  async function relink() {
    try {
      const exe = await api.pickExe();
      if (!exe) return;
      await api.relinkGame(game.id, exe);
      await reload();
      push("success", "Игра переподключена");
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function choose(path: string) {
    try {
      await api.chooseExe(game.id, path);
      await reload();
      push("success", "Файл запуска выбран");
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function remove() {
    setBusy(true);
    try {
      await api.deleteGame(game.id);
      navigate("/");
    } catch (err) {
      push("error", errorMessage(err));
      setBusy(false);
    }
  }

  async function setHidden(hidden: boolean) {
    setBusy(true);
    try {
      await api.updateGame(game.id, { hidden });
      setHideOpen(false);
      if (hidden) {
        push("success", "Игра скрыта. Включите «Показать скрытые игры» в настройках, чтобы вернуть её.");
        navigate("/");
        return;
      }
      await reload();
      push("success", "Игра снова в библиотеке");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function restartAsAdmin() {
    try {
      await api.restartElevated(game.id);
    } catch (err) {
      push("error", errorMessage(err));
    }
  }

  async function openCollections() {
    setBusy(true);
    try {
      const all = await api.listCollections();
      setAllCollections(all);
      setSelectedCollections(page?.collections.map((item) => item.id) ?? []);
      setCollectionsOpen(true);
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function saveCollections() {
    setBusy(true);
    try {
      await api.setGameCollections(game.id, selectedCollections);
      setCollectionsOpen(false);
      await reload();
      push("success", "Коллекции обновлены");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function openFolder() {
    void api.openGameFolder(game.id).catch((err) => push("error", errorMessage(err)));
  }

  return (
    <article
      className="game-page"
      data-testid="game-page"
      style={{ "--accent": accent } as CSSProperties}
    >
      <button className="back" onClick={() => navigate("/")}>
        <ArrowLeft size={14} />
        Библиотека
      </button>

      <div className="hero">
        <div className="hero__bg" style={heroStyle} />
        <div className="hero__veil" />
        <div className="hero__inner">
          <div
            className="hero__cover"
            data-initials={initials(game.title)}
            data-cover={cover ? "image" : "placeholder"}
            style={coverStyle}
          />
          <div className="hero__info">
            <div className="hero__studio">
              {game.developer ?? "Неизвестный разработчик"}
              {game.releaseYear ? ` · ${game.releaseYear}` : ""}
            </div>
            {sourceLabel ? (
              <div className="hero__cover-source">Обложка: {sourceLabel}</div>
            ) : null}
            <div className="hero__title-row">
              {logo ? (
                <h1 className="hero__title hero__title--logo">
                  <img src={logo} alt={game.title} />
                </h1>
              ) : (
                <h1 className="hero__title">{game.title}</h1>
              )}
            </div>
            <div className="chips">
              {game.hidden ? <span className="chip chip--hidden">СКРЫТА</span> : null}
              {game.tags.slice(0, 3).map((tag) => (
                <span className="chip" key={tag}>
                  {tag}
                </span>
              ))}
              {installation?.version ? (
                <span className="chip">v{installation.version}</span>
              ) : null}
            </div>
            <div className="hero__actions">
              <Button
                variant="primary"
                onClick={() => void launch()}
                disabled={missing || needsChoice || launchState !== "idle"}
              >
                <Play size={15} fill="currentColor" />
                {missing
                  ? "Не найдена"
                  : needsChoice
                    ? "Выбрать exe"
                    : launchState === "running"
                      ? "В игре"
                      : launchState === "launching"
                        ? "Запускаю…"
                        : "Играть"}
              </Button>
              <Button variant="ghost" onClick={openFolder} disabled={!installation}>
                <FolderOpen size={15} />
                Папка
              </Button>
              <Button variant="ghost" onClick={openEdit}>
                <Pencil size={15} />
                Изменить
              </Button>
            </div>
          </div>
          <div className="hero__hours">
            <b>{formatDuration(page.stats.totalSec)}</b>
            <span>в игре</span>
          </div>
        </div>
      </div>

      {missing ? (
        <div className="missing-banner" data-testid="missing-banner">
          <div>
            <b>Игра не найдена.</b> Папка удалена или перемещена. Статистика
            сохранена.
          </div>
          <Button variant="ghost" onClick={() => void relink()}>
            <RefreshCw size={14} />
            Указать папку заново
          </Button>
        </div>
      ) : null}

      {needsChoice && installation?.candidates.length ? (
        <div className="choice-banner">
          <div>
            <b>Выберите файл запуска.</b> В папке несколько подходящих exe.
          </div>
          <div className="choice-list">
            {installation.candidates.map((candidate) => (
              <button
                key={candidate.path}
                className="choice"
                onClick={() => void choose(candidate.path)}
              >
                <span>{candidate.path.split(/[\\/]/).pop()}</span>
                <small>{candidate.path}</small>
              </button>
            ))}
          </div>
        </div>
      ) : null}

      <div className="page-grid">
        <div className="page-main">
          <section className="panel">
            <h3>Об игре</h3>
            <p>{game.description || "Описание пока не заполнено."}</p>
            {game.tags.length ? (
              <div className="tags">
                {game.tags.map((tag) => (
                  <button
                    className="tag tag--button"
                    key={tag}
                    onClick={() => navigate(`/?tag=${encodeURIComponent(tag)}`)}
                  >
                    {tag}
                  </button>
                ))}
              </div>
            ) : null}
          </section>

          <section className="panel">
            <h3>Коллекции</h3>
            <div className="tags">
              {page.collections.map((collection) => (
                <button
                  className="tag tag--button"
                  key={collection.id}
                  onClick={() => navigate(`/?collection=${collection.id}`)}
                >
                  {collection.name}
                </button>
              ))}
              <button
                className="tag tag--button tag--accent"
                onClick={() => void openCollections()}
                disabled={busy}
              >
                + Добавить
              </button>
            </div>
          </section>

          <section className="panel">
            <h3>Заметки</h3>
            <p className="notes">{game.notes || "Заметок пока нет."}</p>
          </section>

          <section className="panel">
            <h3>Последние сессии</h3>
            <SessionsTable sessions={page.sessions} />
          </section>
        </div>

        <aside className="page-side">
          <section className="panel stats">
            <div className="stat">
              <b>{formatDuration(page.stats.totalSec)}</b>
              <span>всего</span>
            </div>
            <div className="stat">
              <b>{page.stats.sessionCount}</b>
              <span>сессий</span>
            </div>
            <div className="stat">
              <b>
                {page.stats.lastPlayed
                  ? formatShortDate(page.stats.lastPlayed)
                  : "—"}
              </b>
              <span>запуск</span>
            </div>
          </section>

          <section className="panel">
            <h3>Установка</h3>
            {installation ? (
              <>
                <dl className="install-list">
                  <div className="kv">
                    <dt>Файл</dt>
                    <dd>{installation.exePath.split(/[\\/]/).pop()}</dd>
                  </div>
                  <div className="kv">
                    <dt>Размер</dt>
                    <dd>{formatBytes(installation.installSizeBytes)}</dd>
                  </div>
                  <div className="kv">
                    <dt>Версия</dt>
                    <dd>{installation.version ?? "—"}</dd>
                  </div>
                  <div className="kv">
                    <dt>Статус</dt>
                    <dd className={missing ? "text-bad" : undefined}>
                      {missing
                        ? "не найдена"
                        : installation.status === "needsChoice"
                          ? "нужен выбор"
                          : "на диске"}
                    </dd>
                  </div>
                  <div className="kv kv--path">
                    <dt>Путь</dt>
                    <dd>{installation.rootPath}</dd>
                  </div>
                </dl>
                <div className="path-row">
                  <Button variant="ghost" onClick={openFolder}>
                    Открыть папку
                  </Button>
                  <Button variant="ghost" onClick={openEdit}>
                    Изменить
                  </Button>
                </div>
              </>
            ) : (
              <p className="muted">Установка не найдена.</p>
            )}
          </section>

          <section className="panel">
            <h3>Действия</h3>
            <div className="action-list">
              {!game.manualFields.includes("cover") ? (
                <Button
                  variant="ghost"
                  onClick={() => void refreshCover()}
                  disabled={refreshingCover}
                >
                  <RefreshCw size={15} className={refreshingCover ? "spin" : undefined} />
                  Обновить обложку
                </Button>
              ) : null}
              <Button variant="ghost" onClick={() => void pickCover()}>
                <ImagePlus size={15} />
                Заменить обложку
              </Button>
              <Button variant="ghost" onClick={() => void relink()}>
                <RefreshCw size={15} />
                Переподключить
              </Button>
              <Button
                variant="ghost"
                onClick={() => {
                  if (game.hidden) void setHidden(false);
                  else setHideOpen(true);
                }}
                disabled={busy}
              >
                {game.hidden ? <Eye size={15} /> : <EyeOff size={15} />}
                {game.hidden
                  ? "Показать в библиотеке"
                  : "Скрыть из библиотеки"}
              </Button>
              <Button variant="danger" onClick={() => setDeleteOpen(true)}>
                <Trash2 size={15} />
                Удалить из библиотеки
              </Button>
            </div>
          </section>
        </aside>
      </div>

      <Dialog
        open={editOpen}
        title="Редактировать игру"
        onClose={() => setEditOpen(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setEditOpen(false)}>
              Отмена
            </Button>
            <Button variant="primary" onClick={() => void saveEdit()} disabled={busy}>
              {busy ? "Сохраняю…" : "Сохранить"}
            </Button>
          </>
        }
      >
        <label className="field">
          <span>Название</span>
          <input value={title} onChange={(event) => setTitle(event.target.value)} />
        </label>
        <label className="field">
          <span>Описание</span>
          <textarea
            rows={4}
            value={description}
            onChange={(event) => setDescription(event.target.value)}
          />
        </label>
        <label className="field">
          <span>Заметки</span>
          <textarea
            rows={3}
            value={notes}
            onChange={(event) => setNotes(event.target.value)}
          />
        </label>
        <label className="field">
          <span>Теги через запятую</span>
          <input value={tags} onChange={(event) => setTags(event.target.value)} />
        </label>
        <label className="field">
          <span>Аргументы запуска</span>
          <input value={args} onChange={(event) => setArgs(event.target.value)} />
        </label>
        <label className="field">
          <span>Рабочий каталог</span>
          <input
            value={workingDir}
            onChange={(event) => setWorkingDir(event.target.value)}
          />
        </label>
      </Dialog>

      <Dialog
        open={elevationRequired}
        title="Игра требует прав администратора"
        onClose={dismissElevation}
        footer={
          <>
            <Button variant="ghost" onClick={dismissElevation}>
              Отмена
            </Button>
            <Button variant="ghost" onClick={() => void launchUntracked()}>
              Без учёта времени
            </Button>
            <Button variant="primary" onClick={() => void restartAsAdmin()}>
              Перезапустить от администратора
            </Button>
          </>
        }
      >
        <p>
          Windows покажет запрос UAC. Чтобы записывать время игры, Entropy
          перезапустится от имени администратора и сразу запустит игру. Без
          перезапуска игра запустится, но время не сохранится.
        </p>
      </Dialog>

      <Dialog
        open={collectionsOpen}
        title="Коллекции игры"
        onClose={() => setCollectionsOpen(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setCollectionsOpen(false)}>
              Отмена
            </Button>
            <Button variant="primary" onClick={() => void saveCollections()} disabled={busy}>
              Сохранить
            </Button>
          </>
        }
      >
        {allCollections.length === 0 ? (
          <p className="muted">
            Коллекций пока нет. Создайте их в разделе «Коллекции».
          </p>
        ) : (
          <div className="collection-picker">
            {allCollections.map((collection) => (
              <label key={collection.id} className="collection-picker__row">
                <input
                  type="checkbox"
                  checked={selectedCollections.includes(collection.id)}
                  onChange={(event) =>
                    setSelectedCollections((current) =>
                      event.target.checked
                        ? [...current, collection.id]
                        : current.filter((id) => id !== collection.id),
                    )
                  }
                />
                <span>{collection.name}</span>
                <small>{collection.count}</small>
              </label>
            ))}
          </div>
        )}
      </Dialog>

      <Dialog
        open={hideOpen}
        title="Скрыть игру из библиотеки?"
        onClose={() => setHideOpen(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setHideOpen(false)}>
              Отмена
            </Button>
            <Button
              variant="primary"
              onClick={() => void setHidden(true)}
              disabled={busy}
            >
              Скрыть
            </Button>
          </>
        }
      >
        <p>
          Игра исчезнет из основной библиотеки, но останется в базе со
          статистикой. Вернуть её можно в настройках: «Показать скрытые игры».
        </p>
      </Dialog>

      <Dialog
        open={deleteOpen}
        title="Удалить игру из библиотеки?"
        onClose={() => setDeleteOpen(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setDeleteOpen(false)}>
              Отмена
            </Button>
            <Button variant="danger" onClick={() => void remove()} disabled={busy}>
              Удалить
            </Button>
          </>
        }
      >
        <p>
          Будут удалены {formatDuration(page.stats.totalSec)} статистики. Файлы
          игры на диске это не затронет.
        </p>
      </Dialog>
    </article>
  );
}
