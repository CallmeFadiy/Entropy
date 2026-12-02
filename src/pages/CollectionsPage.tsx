import { ArrowLeft, FolderPlus, Tag, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";

import { api, toAssetUrl } from "../api/client";
import type { Collection } from "../api/types";
import { Button } from "../components/Button";
import { Dialog } from "../components/Dialog";
import { EmptyState } from "../components/EmptyState";
import { useLibrary } from "../hooks/useLibrary";
import { useToasts } from "../hooks/useToasts";
import { errorMessage } from "../lib/errors";

export function CollectionsPage() {
  const { games } = useLibrary();
  const [collections, setCollections] = useState<Collection[]>([]);
  const [loading, setLoading] = useState(true);
  const [createOpen, setCreateOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<Collection | null>(null);
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const { push } = useToasts();
  const navigate = useNavigate();

  async function reload() {
    try {
      setCollections(await api.listCollections());
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void reload();
  }, []);

  async function create() {
    if (!name.trim()) return;
    setBusy(true);
    try {
      const created = await api.createCollection(name.trim());
      setCollections((current) => [...current, created]);
      setName("");
      setCreateOpen(false);
      push("success", "Коллекция создана");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function remove(collection: Collection) {
    setBusy(true);
    try {
      await api.deleteCollection(collection.id);
      setCollections((current) =>
        current.filter((item) => item.id !== collection.id),
      );
      setDeleteTarget(null);
      push("success", "Коллекция удалена");
    } catch (err) {
      push("error", errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="collections-page" data-testid="collections">
      <button className="back" onClick={() => navigate("/")}>
        <ArrowLeft size={14} />
        Библиотека
      </button>
      <div className="library__topline">
        <div>
          <div className="library__eyebrow">CURATED SHELVES</div>
          <h2>Коллекции</h2>
        </div>
        <Button variant="primary" onClick={() => setCreateOpen(true)}>
          <FolderPlus size={15} />
          Новая коллекция
        </Button>
      </div>

      {loading ? (
        <div className="library__loading">Загружаю коллекции…</div>
      ) : collections.length === 0 ? (
        <EmptyState
          title="Коллекций пока нет"
          description="Соберите игры в подборки: «На вечер», «Кооператив», «Не пройдено»."
          action={
            <Button variant="primary" onClick={() => setCreateOpen(true)}>
              Создать коллекцию
            </Button>
          }
        />
      ) : (
        <div className="collections-grid">
          {collections.map((collection) => {
            const game = games.find((item) =>
              item.collectionIds.includes(collection.id),
            );
            const cover = toAssetUrl(game?.coverFile ?? game?.heroFile ?? null);
            return (
              <article key={collection.id} className="collection-card">
                <button
                  className="collection-card__art"
                  onClick={() => navigate(`/?collection=${collection.id}`)}
                  style={
                    cover
                      ? {
                          backgroundImage: `linear-gradient(180deg, rgba(7,5,13,.12), rgba(7,5,13,.86)), url("${cover}")`,
                        }
                      : undefined
                  }
                >
                  <Tag size={18} />
                  <span>{String(collection.count).padStart(2, "0")} игр</span>
                </button>
                <div className="collection-card__foot">
                  <div>
                    <b>{collection.name}</b>
                    <span>Открыть подборку</span>
                  </div>
                  <button
                    className="icon-button"
                    aria-label={`Удалить ${collection.name}`}
                    onClick={() => setDeleteTarget(collection)}
                    disabled={busy}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </article>
            );
          })}
        </div>
      )}

      <Dialog
        open={deleteTarget !== null}
        title="Удалить коллекцию?"
        onClose={() => setDeleteTarget(null)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setDeleteTarget(null)}>
              Отмена
            </Button>
            <Button
              variant="danger"
              onClick={() => deleteTarget && void remove(deleteTarget)}
              disabled={busy}
            >
              Удалить
            </Button>
          </>
        }
      >
        <p className="muted">
          «{deleteTarget?.name}» исчезнет из библиотеки. Сами игры и их
          статистика останутся на месте.
        </p>
      </Dialog>

      <Dialog
        open={createOpen}
        title="Новая коллекция"
        onClose={() => setCreateOpen(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setCreateOpen(false)}>
              Отмена
            </Button>
            <Button variant="primary" onClick={() => void create()} disabled={busy}>
              Создать
            </Button>
          </>
        }
      >
        <label className="field">
          <span>Название</span>
          <input
            autoFocus
            value={name}
            onChange={(event) => setName(event.target.value)}
            placeholder="Например, «На вечер»"
            onKeyDown={(event) => {
              if (event.key === "Enter") void create();
            }}
          />
        </label>
      </Dialog>
    </section>
  );
}
