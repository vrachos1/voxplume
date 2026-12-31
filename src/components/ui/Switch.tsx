import React, { createContext, useContext } from "react";

/** Settings draws a small track; the other pages an On/Off button. */
export const SwitchTrack = createContext(false);

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Names the switch for assistive tech when no visible label points at it. */
  ariaLabel?: string;
  /** The id of a visible label that names the switch. */
  ariaLabelledBy?: string;
}

/** The on/off switch on its own; ToggleSwitch puts it in a settings row. */
export const Switch: React.FC<SwitchProps> = ({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
  ariaLabelledBy,
}) => {
  const track = useContext(SwitchTrack);
  return (
    <label
      className={`flex items-center ${disabled ? "cursor-not-allowed" : "cursor-pointer"}`}
    >
      <input
        type="checkbox"
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        value=""
        className="sr-only peer"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {track ? (
        <span className="flex items-center gap-2">
          <span className="min-w-6 text-end text-[13px] text-ink-2">
            {checked ? "On" : "Off"}
          </span>
          <span
            aria-hidden="true"
            data-on={checked}
            className="relative block h-6 w-11 rounded-[2px] border border-line-strong bg-surface transition-colors duration-[120ms] data-[on=true]:border-primary data-[on=true]:bg-primary peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-text peer-disabled:border-dashed peer-disabled:bg-surface-disabled after:absolute after:start-[3px] after:top-[3px] after:h-4 after:w-4 after:rounded-[1px] after:bg-ink-3 after:transition-transform after:duration-[120ms] after:content-[''] data-[on=true]:after:translate-x-5 data-[on=true]:after:bg-on-primary rtl:data-[on=true]:after:-translate-x-5"
          />
        </span>
      ) : (
        <span
          aria-hidden="true"
          className={`inline-flex h-10 min-w-[86px] items-center justify-center gap-2 rounded-control border px-3 font-mono text-[11.5px] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-text ${
            disabled
              ? "border-dashed border-line-strong bg-surface-disabled text-ink-3"
              : checked
                ? "cut-corner border-text bg-surface font-semibold text-text"
                : "border-field-line text-ink-2"
          }`}
        >
          <i
            className={`size-2 rounded-full border-[1.5px] border-current ${checked ? "bg-current" : ""}`}
          />
          {checked ? "On" : "Off"}
        </span>
      )}
    </label>
  );
};
