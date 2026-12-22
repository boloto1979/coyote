import { api, type Listening } from "./api";

function clock(seconds: number): string {
  const total = Math.round(seconds);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}

export function ListeningControls({ listening }: { listening: Listening }) {
  const { phase, position, duration } = listening;
  const preparing = phase === "preparing";

  return (
    <div className="listening">
      <progress
        aria-label="Progresso do áudio"
        max={duration || 1}
        value={preparing ? undefined : position}
      />
      <div className="actions">
        <span role="status">
          {preparing ? "Preparando…" : `${clock(position)} de ${clock(duration)}`}
        </span>
        {!preparing && (
          <button type="button" onClick={() => void api.togglePause()}>
            {phase === "paused" ? "Continuar" : "Pausar"}
          </button>
        )}
        <button type="button" onClick={() => void api.stopListening()}>
          {preparing ? "Cancelar" : "Parar"}
        </button>
      </div>
    </div>
  );
}
