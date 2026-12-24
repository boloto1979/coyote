import { useCallback, useEffect, useState } from "react";
import { api } from "./api";

const UNDO_MS = 8000;

export function useDismissal(onError: (error: unknown) => void) {
  const [undoable, setUndoable] = useState<number | null>(null);

  const dismiss = useCallback(
    (id: number) => void api.dismiss(id).then(() => setUndoable(id), onError),
    [onError],
  );

  const undo = useCallback(() => {
    if (undoable === null) return;
    setUndoable(null);
    api.restore(undoable).catch(onError);
  }, [undoable, onError]);

  useEffect(() => {
    if (undoable === null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (!event.ctrlKey || event.shiftKey || event.key.toLowerCase() !== "z") return;
      event.preventDefault();
      undo();
    };
    const timer = window.setTimeout(() => setUndoable(null), UNDO_MS);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [undoable, undo]);

  return { dismiss, undo, canUndo: undoable !== null };
}
