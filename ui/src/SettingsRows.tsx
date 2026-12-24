import { useEffect, useId, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { Icon } from "./Icon";

export function Group({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <h2 id={id}>{title}</h2>
      <div className="group">{children}</div>
    </section>
  );
}

interface LinkRowProps {
  label: string;
  value: string;
  disabled?: boolean;
  onClick?: () => void;
}

export function LinkRow({ label, value, disabled, onClick }: LinkRowProps) {
  return (
    <button type="button" className="row" disabled={disabled} onClick={onClick}>
      <span>{label}</span>
      <span className="value">{value}</span>
      <Icon name="forward" />
    </button>
  );
}

interface SwitchRowProps {
  label: string;
  detail?: string;
  checked: boolean;
  disabled?: boolean;
  onChange?: (checked: boolean) => void;
}

export function SwitchRow({ label, detail, checked, disabled, onChange }: SwitchRowProps) {
  return (
    <label className="row" aria-disabled={disabled}>
      <span>
        {label}
        {detail && <small>{detail}</small>}
      </span>
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange?.(event.target.checked)}
      />
    </label>
  );
}

interface ChoiceRowProps<T extends string> {
  label: string;
  value: T;
  options: { value: T; label: string; disabled?: boolean }[];
  disabled?: boolean;
  onChange?: (value: T) => void;
}

export function ChoiceRow<T extends string>(props: ChoiceRowProps<T>) {
  const { label, value, options, disabled, onChange } = props;
  const [open, setOpen] = useState(false);
  const id = useId();
  const current = options.find((option) => option.value === value);

  return (
    <>
      <button
        type="button"
        className="row"
        disabled={disabled}
        aria-expanded={open}
        aria-controls={id}
        onClick={() => setOpen(!open)}
      >
        <span>{label}</span>
        <span className="field">
          {current?.label}
          <Icon name="select" />
        </span>
      </button>
      {open && (
        <div id={id} className="options" role="radiogroup" aria-label={label}>
          {options.map((option) => (
            <label key={option.value} aria-disabled={option.disabled}>
              <input
                type="radio"
                name={id}
                checked={option.value === value}
                disabled={option.disabled}
                onChange={() => onChange?.(option.value)}
              />
              {option.label}
            </label>
          ))}
        </div>
      )}
    </>
  );
}

interface SliderRowProps {
  label: string;
  value: number;
  disabled?: boolean;
  onCommit: (value: number) => void;
}

export function SliderRow({ label, value, disabled, onCommit }: SliderRowProps) {
  const input = useRef<HTMLInputElement>(null);
  const [draft, setDraft] = useState(value);

  useEffect(() => setDraft(value), [value]);

  useEffect(() => {
    const element = input.current;
    const commit = () => element && onCommit(element.valueAsNumber);
    element?.addEventListener("change", commit);
    return () => element?.removeEventListener("change", commit);
  }, [onCommit]);

  return (
    <label className="row" aria-disabled={disabled}>
      <span>{label}</span>
      <input
        ref={input}
        type="range"
        min={0}
        max={100}
        step={5}
        value={draft}
        disabled={disabled}
        style={{ "--filled": `${draft}%` } as CSSProperties}
        onChange={(event) => setDraft(event.target.valueAsNumber)}
      />
    </label>
  );
}
