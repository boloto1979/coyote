import { api, type Listening } from "./api";
import { IconButton } from "./IconButton";
import type { TextKey } from "./text";
import { useText } from "./usePreferences";

const STATUS: Record<Listening["phase"], TextKey> = {
  preparing: "listening.preparing",
  playing: "listening.now",
  paused: "listening.paused",
};

interface Props {
  phase: Listening["phase"];
  onDismiss: () => void;
  onOpen: () => void;
}

export function NowPlayingControls({ phase, onDismiss, onOpen }: Props) {
  const { t } = useText();

  return (
    <div className="card-footer">
      <span className="now" role="status">
        {t(STATUS[phase])}
      </span>
      <IconButton icon="dismiss" label={t("news.dismiss")} onClick={onDismiss} />
      <IconButton
        icon="listen"
        label={t(phase === "paused" ? "listening.resume" : "listening.pause")}
        disabled={phase === "preparing"}
        onClick={() => void api.togglePause()}
      />
      <IconButton icon="open" label={t("news.open")} onClick={onOpen} />
    </div>
  );
}
