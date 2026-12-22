import { Icon, type IconName } from "./Icon";

interface Props {
  icon: IconName;
  label: string;
  onClick: () => void;
  primary?: boolean;
}

export function IconButton({ icon, label, onClick, primary }: Props) {
  return (
    <button
      type="button"
      className={primary ? "icon-button primary" : "icon-button"}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <Icon name={icon} />
    </button>
  );
}
