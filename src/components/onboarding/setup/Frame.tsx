import React from "react";
import { ChevronLeft, Contrast } from "lucide-react";
import { Button } from "../../ui/Button";
import BrandLogo from "../../icons/BrandLogo";
import { useSettings } from "@/hooks/useSettings";
import { applyTheme } from "@/lib/utils/theme";
import { useOnboardingStore } from "../onboardingStore";
import { useSetupText } from "./text";
import "./setup.css";

export type Feature = "dictate" | "correct" | "rewrite";
const FEATURES: Feature[] = ["dictate", "correct", "rewrite"];

const ThemeButton = () => {
  const words = useSetupText();
  const { updateSetting } = useSettings();
  const preview = useOnboardingStore((s) => s.preview);
  const toggle = () => {
    const root = document.documentElement;
    const dark = root.dataset.theme
      ? root.dataset.theme === "dark"
      : window.matchMedia("(prefers-color-scheme: dark)").matches;
    const next = dark ? "light" : "dark";
    applyTheme(next);
    if (!preview) updateSetting("theme", next);
  };
  return (
    <button
      type="button"
      onClick={toggle}
      aria-label={words.theme}
      title={words.theme}
      className="grid size-[28px] cursor-pointer place-items-center rounded-control text-text hover:bg-wash"
    >
      <Contrast size={15} aria-hidden="true" />
    </button>
  );
};

/** Dictate — Correct — Rewrite, filled as far as you've come. */
const Path: React.FC<{ at: number }> = ({ at }) => {
  const words = useSetupText();
  return (
    <ol className="m-0 flex list-none items-center gap-[8px] p-0 text-label">
      {FEATURES.map((f, i) => (
        <React.Fragment key={f}>
          {i > 0 && (
            <li
              aria-hidden="true"
              className={`h-px w-[56px] ${i <= at ? "bg-text" : "bg-line-strong"}`}
            />
          )}
          <li
            aria-current={i === at ? "step" : undefined}
            className={`flex items-center gap-[6px] ${i === at ? "font-bold text-text" : "text-ink-3"}`}
          >
            <i
              aria-hidden="true"
              className={`size-[7px] rotate-45 border border-current ${i <= at ? "bg-current text-text" : ""}`}
            />
            {words[f]}
          </li>
        </React.Fragment>
      ))}
    </ol>
  );
};

interface FrameProps {
  /** Which feature this screen belongs to; 3 once all three are behind. */
  at?: number;
  /** Top right, in place of the path. */
  corner?: React.ReactNode;
  onBack?: () => void;
  /** Left of the footer when there is no Back. */
  note?: React.ReactNode;
  onLater?: () => void;
  primary?: React.ReactNode;
  children: React.ReactNode;
  /** A dialog over the whole screen. */
  over?: React.ReactNode;
}

/** The 720 × 600 frame every setup screen shares. */
export const Frame: React.FC<FrameProps> = ({
  at,
  corner,
  onBack,
  note,
  onLater,
  primary,
  children,
  over,
}) => {
  const words = useSetupText();
  return (
    <div
      data-onboarding=""
      className="flex h-full w-full cursor-default overflow-hidden bg-background select-none"
    >
      <div className="relative m-auto flex h-[600px] w-[720px] shrink-0 flex-col px-[40px] font-ui text-body leading-[1.5] text-text antialiased">
        <header className="flex h-[72px] flex-none items-center gap-[16px] border-b border-line-strong">
          <BrandLogo />
          <ThemeButton />
          <div className="ms-auto">
            {corner ?? (at != null && <Path at={at} />)}
          </div>
        </header>
        <main className="flex min-h-0 flex-1 flex-col py-[16px]">
          {children}
        </main>
        <footer className="flex h-[76px] flex-none items-center gap-[12px] border-t border-line-strong">
          {onBack ? (
            <button
              type="button"
              onClick={onBack}
              className="-ms-[6px] flex cursor-pointer items-center gap-[4px] rounded-control px-[6px] py-[6px] text-small text-ink-2 hover:text-text"
            >
              <ChevronLeft size={14} aria-hidden="true" />
              {words.back}
            </button>
          ) : (
            <span className="text-small text-ink-3">{note}</span>
          )}
          <div className="ms-auto flex items-center gap-[10px]">
            {onLater && (
              <Button variant="secondary" size="lg" onClick={onLater}>
                {words.later}
              </Button>
            )}
            {primary}
          </div>
        </footer>
        {over}
      </div>
    </div>
  );
};

/** A screen's heading. */
export const Title: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => (
  <h1 className="m-0 font-display text-title font-[650] leading-[1.15] tracking-[-0.015em] text-balance">
    {children}
  </h1>
);

interface ChoiceProps {
  on: boolean;
  onPick: () => void;
  name: React.ReactNode;
  sub: React.ReactNode;
  size: React.ReactNode;
  children?: React.ReactNode;
}

/** One of a short list of options, marked with the brand's diamond. */
export const Choice: React.FC<ChoiceProps> = ({
  on,
  onPick,
  name,
  sub,
  size,
  children,
}) => (
  <div
    className={`flex items-center gap-[12px] rounded-card border bg-surface px-[14px] ${on ? "border-text ring-1 ring-text" : "border-line"}`}
  >
    <button
      type="button"
      role="radio"
      aria-checked={on}
      onClick={onPick}
      className="flex min-w-0 flex-1 cursor-pointer items-center gap-[14px] py-[9px] text-start"
    >
      <i
        aria-hidden="true"
        className={`size-[8px] shrink-0 rotate-45 border border-text ${on ? "bg-text" : ""}`}
      />
      <span className="min-w-0 flex-1">
        <b className="block">{name}</b>
        <span className="block text-small text-ink-2">{sub}</span>
      </span>
      <span className="shrink-0 font-mono text-label text-ink-2">{size}</span>
    </button>
    {children}
  </div>
);

interface DownloadDialogProps {
  name: string;
  /** 0–1. */
  progress: number;
  detail: string;
  failed?: boolean;
  onRetry: () => void;
  onCancel: () => void;
  onCarryOn: () => void;
}

/** The download, over the setup screen. */
export const DownloadDialog: React.FC<DownloadDialogProps> = ({
  name,
  progress,
  detail,
  failed = false,
  onRetry,
  onCancel,
  onCarryOn,
}) => {
  const words = useSetupText();
  const percent = Math.min(100, Math.floor(progress * 100));
  return (
    <div className="absolute inset-0 z-40 grid place-items-center bg-background/80">
      <div
        role="dialog"
        aria-modal="true"
        aria-label={words.downloading}
        className="cut-corner w-[320px] animate-rise border border-text bg-surface p-[18px]"
      >
        <h2 className="m-0 font-display text-[19px] font-[650]">
          {words.downloading}
        </h2>
        <p className="m-0 text-small text-ink-2">{name}</p>
        <div
          role="progressbar"
          aria-valuenow={percent}
          aria-valuemin={0}
          aria-valuemax={100}
          className="relative mt-[18px] h-px bg-line-strong"
        >
          <span
            className="absolute start-0 -top-[0.5px] h-[2px] bg-text"
            style={{ width: `${percent}%` }}
          />
          <i
            aria-hidden="true"
            className="absolute -top-[3px] size-[7px] -translate-x-1/2 rotate-45 bg-text"
            style={{ insetInlineStart: `${percent}%` }}
          />
        </div>
        <p
          role="status"
          className="m-0 mt-[10px] flex justify-between gap-[12px] font-mono text-label text-ink-2"
        >
          <span>{failed ? words.failed : detail}</span>
          {!failed && <span>{percent}%</span>}
        </p>
        <div className="mt-[18px] flex items-center justify-between">
          <button
            type="button"
            onClick={onCancel}
            className="cursor-pointer text-small text-ink-2 hover:text-text"
          >
            {words.cancel}
          </button>
          <Button variant="secondary" onClick={failed ? onRetry : onCarryOn}>
            {failed ? words.retry : words.carryOn}
          </Button>
        </div>
      </div>
    </div>
  );
};
