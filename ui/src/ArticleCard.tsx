import { useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Article, Listening } from "./api";
import { ListeningControls } from "./ListeningControls";
import { errorMessage, publishedLabel } from "./messages";
import { SiteIcon } from "./SiteIcon";

const DISMISS_DISTANCE = 110;
const EXIT_MS = 160;

interface Props {
  article: Article;
  listening: Listening | null;
  failureCode: string | null;
  onDismiss: (id: number) => void;
  onListen: (id: number) => void;
  onOpen: (id: number) => void;
}

export function ArticleCard({ article, listening, failureCode, onDismiss, onListen, onOpen }: Props) {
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
      <SiteIcon url={article.site_icon_url} name={article.site_name} />
      <div className="card-body">
        <h2 title={article.title}>{article.title}</h2>
        <p>
          {publishedLabel(article.published_at)} · {article.site_name}
        </p>
        {failureCode && (
          <p className="failure" role="alert">
            {errorMessage(failureCode)}
          </p>
        )}
        {listening ? (
          <ListeningControls listening={listening} />
        ) : (
          <div className="actions">
            <button type="button" onClick={() => dismiss()}>
              Passar
            </button>
            <button type="button" onClick={() => onListen(article.id)}>
              Ouvir
            </button>
            <button type="button" className="primary" onClick={() => onOpen(article.id)}>
              Abrir
            </button>
          </div>
        )}
      </div>
    </article>
  );
}
