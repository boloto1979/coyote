import { api, type Listening } from "./api";
import { clock } from "./clock";
import { IconButton } from "./IconButton";
import { useText } from "./usePreferences";

interface Props {
  listening: Listening;
  onOpen: () => void;
}

export function ListeningControls({ listening, onOpen }: Props) {
  const { t } = useText();
  const { phase, position, duration } = listening;
  const preparing = phase === "preparing";
  const paused = phase === "paused";

  return (
    <>
      <progress
        aria-label={t("listening.progress_label")}
        max={duration || 1}
        value={preparing ? undefined : position}
      />
      <div className="card-footer">
        <span role="status">
          {preparing
            ? t("listening.preparing")
            : t("listening.progress", { position: clock(position), duration: clock(duration) })}
        </span>
        {!preparing && (
          <IconButton
            primary
            icon={paused ? "resume" : "pause"}
            label={t(paused ? "listening.resume" : "listening.pause")}
            onClick={() => void api.togglePause()}
          />
        )}
        <IconButton
          icon="stop"
          label={t(preparing ? "listening.cancel" : "listening.stop")}
          onClick={() => void api.stopListening()}
        />
        <IconButton icon="open" label={t("news.open")} onClick={onOpen} />
      </div>
    </>
  );
}
