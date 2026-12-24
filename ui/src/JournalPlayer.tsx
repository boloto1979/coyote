import { api, type Listening, type Place } from "./api";
import { clock } from "./clock";
import { IconButton } from "./IconButton";
import { useText } from "./usePreferences";

interface Props {
  listening: Listening;
  place: Place;
  title: string;
}

export function JournalPlayer({ listening, place, title }: Props) {
  const { t } = useText();
  const { phase, position, duration } = listening;
  const { current, total } = place;
  const preparing = phase === "preparing";
  const paused = phase === "paused";

  return (
    <section className="player" aria-label={t("journal.player")}>
      <strong title={title}>{title}</strong>
      <progress
        aria-label={t("listening.progress_label")}
        max={duration || 1}
        value={preparing ? undefined : position}
      />
      <div className="card-footer">
        <span>
          {preparing
            ? t("journal.preparing", { current, total })
            : t("journal.remaining", { current, total, time: clock(duration - position) })}
        </span>
        <IconButton
          primary
          icon={paused ? "resume" : "pause"}
          label={t(paused ? "listening.resume" : "listening.pause")}
          disabled={preparing}
          onClick={() => void api.togglePause()}
        />
        <IconButton
          icon="skip"
          label={t("journal.skip")}
          disabled={current === total}
          onClick={() => void api.skip()}
        />
        <IconButton
          icon="stop"
          label={t("listening.stop")}
          onClick={() => void api.stopListening()}
        />
      </div>
    </section>
  );
}
