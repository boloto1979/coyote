import { Icon, type IconName } from "./Icon";

interface Props {
  icon: IconName;
  label: string;
  onClick: () => void;
  primary?: boolean;
  disabled?: boolean;
}

export function IconButton({ icon, label, onClick, primary, disabled }: Props) {
  return (
    <button
      type="button"
      className={primary ? "icon-button primary" : "icon-button"}
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={onClick}
    >
      <Icon name={icon} />
    </button>
  );
}
