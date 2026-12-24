import { useCallback, useEffect, useState } from "react";
import { api } from "./api";
import { ArticleCard } from "./ArticleCard";
import { Icon } from "./Icon";
import { IconButton } from "./IconButton";
import { JournalPlayer } from "./JournalPlayer";
import { useBookmarks } from "./useBookmarks";
import { useDismissal } from "./useDismissal";
import { useListening } from "./useListening";
import { useLive } from "./useLive";
import { useText } from "./usePreferences";

interface Props {
  onSettings: () => void;
  onSites: () => void;
}

export function NewsView({ onSettings, onSites }: Props) {
  const { t, count, error } = useText();
  const [problem, setProblem] = useState<unknown>(null);
  const [refreshing, setRefreshing] = useState(false);
  const report = useCallback((reason: unknown) => setProblem(reason), []);
  const articles = useLive(api.articles, report);
  const sites = useLive(api.sites, report);
  const { listening, failures } = useListening();
  const bookmarks = useBookmarks(report);
  const { dismiss, undo, canUndo } = useDismissal(report);
  const playing = articles?.find((article) => article.id === listening?.article_id);
  const canListenAll = !listening?.journal && articles !== undefined && articles.length > 1;
  const broken = sites?.filter((site) => site.last_error).length ?? 0;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!event.ctrlKey || event.key.toLowerCase() !== "r") return;
      event.preventDefault();
      if (event.repeat) return;
      setProblem(null);
      setRefreshing(true);
      api
        .refresh()
        .catch(report)
        .finally(() => setRefreshing(false));
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [report]);

  return (
    <>
      <header>
        <div className="heading">
          <h1>{t("news.title")}</h1>
          <span className="counter" role="status">
            {refreshing
              ? t("news.refreshing")
              : articles && articles.length > 0 && count("news.unread", articles.length)}
          </span>
        </div>
        {canListenAll && (
          <button
            type="button"
            className="listen-all"
            onClick={() => void api.listenAll().catch(report)}
          >
            <Icon name="listen" />
            {t("journal.listen_all")}
          </button>
        )}
        <IconButton icon="settings" label={t("settings.title")} onClick={onSettings} />
      </header>
      {problem !== null && (
        <p className="notice" role="status">
          {error(problem)}
        </p>
      )}
      {broken > 0 && (
        <button type="button" className="notice" onClick={onSites}>
          {count("news.broken_sites", broken)}
        </button>
      )}
      {articles && articles.length > 0 && (
        <section className="list">
          {articles.map((article) => (
            <ArticleCard
              key={article.id}
              article={article}
              listening={listening?.article_id === article.id ? listening : null}
              bookmark={bookmarks.find((mark) => mark.article_id === article.id) ?? null}
              failureCode={failures[article.id] ?? null}
              onListen={(id, fromStart) => void api.listen(id, fromStart).catch(report)}
              onDismiss={dismiss}
              onOpen={(id) => void api.open(id).catch(report)}
            />
          ))}
        </section>
      )}
      {articles?.length === 0 && sites && (
        <section className="empty">
          <h2>{t(sites.length ? "news.up_to_date" : "news.no_sites")}</h2>
          {sites.length ? (
            <button type="button" onClick={() => void api.hide()}>
              {t("news.close")}
            </button>
          ) : (
            <button type="button" className="primary" onClick={onSites}>
              {t("news.add_site")}
            </button>
          )}
        </section>
      )}
      {canUndo && (
        <div className="undo" role="status">
          <span>{t("news.dismissed")}</span>
          <button type="button" className="primary" onClick={undo}>
            {t("news.undo")}
          </button>
        </div>
      )}
      {listening?.journal && (
        <JournalPlayer
          listening={listening}
          place={listening.journal}
          title={playing?.translation ?? playing?.title ?? ""}
        />
      )}
    </>
  );
}
