import type { Bookmark } from "./api";
import { clock } from "./clock";
import { IconButton } from "./IconButton";
import { useText } from "./usePreferences";

interface Props {
  bookmark: Bookmark;
  onDismiss: () => void;
  onRestart: () => void;
  onResume: () => void;
  onOpen: () => void;
}

export function BookmarkControls({ bookmark, onDismiss, onRestart, onResume, onOpen }: Props) {
  const { t } = useText();
  const { position, duration } = bookmark;

  return (
    <>
      <progress aria-label={t("listening.progress_label")} max={duration} value={position} />
      <div className="card-footer">
        <span>
          {t("listening.progress", { position: clock(position), duration: clock(duration) })}
        </span>
        <IconButton icon="dismiss" label={t("news.dismiss")} onClick={onDismiss} />
        <IconButton icon="restart" label={t("listening.restart")} onClick={onRestart} />
        <IconButton icon="resume" label={t("listening.resume")} onClick={onResume} />
        <IconButton icon="open" label={t("news.open")} onClick={onOpen} />
      </div>
    </>
  );
}
