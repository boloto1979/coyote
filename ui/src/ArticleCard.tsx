import { useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Article, Bookmark, Listening } from "./api";
import { BookmarkControls } from "./BookmarkControls";
import { IconButton } from "./IconButton";
import { ListeningControls } from "./ListeningControls";
import { NowPlayingControls } from "./NowPlayingControls";
import { useText } from "./usePreferences";

const DISMISS_DISTANCE = 110;
const EXIT_MS = 160;

interface Props {
  article: Article;
  listening: Listening | null;
  bookmark: Bookmark | null;
  failureCode: string | null;
  onDismiss: (id: number) => void;
  onListen: (id: number, fromStart?: boolean) => void;
  onOpen: (id: number) => void;
}

export function ArticleCard(props: Props) {
  const { article, listening, bookmark, failureCode, onDismiss, onListen, onOpen } = props;
  const { t, date, error } = useText();
  const card = useRef<HTMLElement>(null);
  const start = useRef<number | null>(null);
  const [offset, setOffset] = useState(0);
  const [leaving, setLeaving] = useState(false);

  const dismiss = (direction = 1) => {
    if (leaving) return;
    const next = card.current?.nextElementSibling ?? card.current?.previousElementSibling;
    if (next instanceof HTMLElement) next.focus({ preventScroll: true });
    setLeaving(true);
    setOffset(direction * 420);
    window.setTimeout(() => onDismiss(article.id), EXIT_MS);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.target !== event.currentTarget) return;
    const siblings: Record<string, Element | null> = {
      ArrowDown: event.currentTarget.nextElementSibling,
      ArrowUp: event.currentTarget.previousElementSibling,
    };
    if (event.key in siblings) {
      event.preventDefault();
      (siblings[event.key] as HTMLElement | null)?.focus();
    } else if (event.key === "Delete" || event.key === "Backspace") {
      dismiss();
    } else if (event.key === "Enter") {
      onOpen(article.id);
    }
  };

  const onPointerDown = (event: PointerEvent<HTMLElement>) => {
    if (event.button !== 0 || (event.target as Element).closest("button")) return;
    start.current = event.clientX;
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: PointerEvent) => {
    if (start.current !== null) setOffset(event.clientX - start.current);
  };

  const onPointerUp = () => {
    if (start.current === null) return;
    start.current = null;
    if (Math.abs(offset) >= DISMISS_DISTANCE) dismiss(Math.sign(offset));
    else setOffset(0);
  };

  const onPointerCancel = () => {
    start.current = null;
    setOffset(0);
  };

  return (
    <article
      ref={card}
      className={start.current === null ? "card settling" : "card"}
      style={{ transform: `translateX(${offset}px)`, opacity: leaving ? 0 : 1 }}
      tabIndex={0}
      aria-label={article.title}
      onKeyDown={onKeyDown}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerCancel}
    >
      <h2 title={article.title}>{article.translation ?? article.title}</h2>
      {failureCode && (
        <p className="failure" role="alert">
          {error(failureCode)}
        </p>
      )}
      {listening?.journal && (
        <NowPlayingControls
          phase={listening.phase}
          onDismiss={() => dismiss()}
          onOpen={() => onOpen(article.id)}
        />
      )}
      {listening && !listening.journal && (
        <ListeningControls listening={listening} onOpen={() => onOpen(article.id)} />
      )}
      {!listening && bookmark && (
        <BookmarkControls
          bookmark={bookmark}
          onDismiss={() => dismiss()}
          onRestart={() => onListen(article.id, true)}
          onResume={() => onListen(article.id)}
          onOpen={() => onOpen(article.id)}
        />
      )}
      {!listening && !bookmark && (
        <div className="card-footer">
          <span>{date(article.published_at)}</span>
          <IconButton icon="dismiss" label={t("news.dismiss")} onClick={() => dismiss()} />
          <IconButton icon="listen" label={t("news.listen")} onClick={() => onListen(article.id)} />
          <IconButton icon="open" label={t("news.open")} onClick={() => onOpen(article.id)} />
        </div>
      )}
    </article>
  );
}
