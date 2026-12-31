// The approved page frame: title and rule, the work column, and a side column
// that drops below on a narrow window.

import React from "react";
import { InfoTooltip } from "./InfoTooltip";

export const Page: React.FC<{
  title: React.ReactNode;
  sub?: React.ReactNode;
  end?: React.ReactNode;
  side?: React.ReactNode;
  /** The work column fills the window and scrolls inside (Models). */
  fill?: boolean;
  className?: string;
  children: React.ReactNode;
}> = ({ title, sub, end, side, fill, className = "", children }) => (
  <div className={`page text-start ${fill ? "page-fill" : ""} ${className}`}>
    <div className="page-work">
      <header className="page-head">
        <div className="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3.5">
          <h1>{title}</h1>
          {sub && (
            <span className="self-center">
              <InfoTooltip text={sub} placement="below" />
            </span>
          )}
        </div>
        {end && (
          <div
            className={`flex shrink-0 items-center gap-2 text-ink-2 ${
              typeof end === "string" ? "font-mono text-[11px] uppercase" : ""
            }`}
          >
            {end}
          </div>
        )}
      </header>
      {children}
    </div>
    {side && <aside className="page-side">{side}</aside>}
  </div>
);

/** A small mono heading over a rule, and what it covers. */
export const Block: React.FC<{
  label: React.ReactNode;
  note?: React.ReactNode;
  /** What the block is for, behind an info button. */
  info?: React.ReactNode;
  children?: React.ReactNode;
  className?: string;
}> = ({ label, note, info, children, className = "" }) => (
  <section className={`min-w-0 ${className}`}>
    <div className="flex items-baseline justify-between gap-3 border-b border-line-strong pb-0.5 font-mono text-[11px] uppercase text-ink-2">
      <h2 className="flex items-center gap-[6px]">
        {label}
        {info && <InfoTooltip text={info} />}
      </h2>
      {note && <span className="text-end">{note}</span>}
    </div>
    {children}
  </section>
);

/** A shortcut as keys: "ctrl+space" reads "Ctrl + Space". */
export const keyText = (binding: string | undefined) =>
  (binding ?? "")
    .split("+")
    .filter(Boolean)
    .map((k) => k.charAt(0).toUpperCase() + k.slice(1))
    .join(" + ");

export const Keys: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <kbd className="keycap">{children}</kbd>
);

/** Ready: solid edge and filled dot. Not ready: dashed and hollow. */
export const StateChip: React.FC<{
  on: boolean;
  children: React.ReactNode;
}> = ({ on, children }) => (
  <span
    className={`inline-flex h-8 shrink-0 items-center gap-1.5 rounded-control border px-2.5 font-mono text-[11.5px] ${
      on
        ? "border-text bg-surface text-text"
        : "border-dashed border-line-strong text-ink-2"
    }`}
  >
    <i
      aria-hidden="true"
      className={`size-2 rounded-full border-[1.5px] border-current ${on ? "bg-current" : ""}`}
    />
    {children}
  </span>
);
