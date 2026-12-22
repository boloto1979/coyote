const PATHS = {
  back: "M15 5l-7 7 7 7",
  close: "M6 6l12 12M18 6L6 18",
  refresh: "M20 11a8 8 0 1 0-2 6M20 5v6h-6",
  sites: "M5 7h14M5 12h14M5 17h9",
};

interface Props {
  icon: keyof typeof PATHS;
  label: string;
  onClick: () => void;
  disabled?: boolean;
  busy?: boolean;
}

export function IconButton({ icon, label, onClick, disabled, busy }: Props) {
  return (
    <button
      type="button"
      className={busy ? "icon-button busy" : "icon-button"}
      aria-label={label}
      title={label}
      onClick={onClick}
      disabled={disabled}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d={PATHS[icon]} />
      </svg>
    </button>
  );
}
