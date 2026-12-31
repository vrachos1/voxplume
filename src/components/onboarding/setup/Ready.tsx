import React from "react";
import { Button } from "../../ui/Button";
import { Switch, SwitchTrack } from "../../ui/Switch";
import { TextLink } from "../../ui/TextLink";
import { keycapLabel, type OSType } from "@/lib/utils/keyboard";
import { useSettings } from "@/hooks/useSettings";
import { useOnboardingStore } from "../onboardingStore";
import { Frame, Title } from "./Frame";
import { useSetupText } from "./text";

export type Status = "on" | "downloading" | "off";

interface ReadyProps {
  os: OSType;
  dictate: Status;
  correct: Status;
  rewrite: Status;
  onSetUp: (to: "dictateSetup" | "correctSetup" | "rewriteSetup") => void;
  onBack: () => void;
  onDone: () => void;
}

/** What is on, what is not, and how to finish either. */
export const Ready: React.FC<ReadyProps> = ({
  os,
  dictate,
  correct,
  rewrite,
  onSetUp,
  onBack,
  onDone,
}) => {
  const words = useSetupText();
  const { getSetting } = useSettings();
  const { atLogin, set } = useOnboardingStore();
  const keys = (id: string) =>
    keycapLabel(getSetting("bindings")?.[id]?.current_binding ?? "", os);
  const state = {
    on: words.on,
    downloading: words.downloadingState,
    off: words.notSetUp,
  };
  const rows = [
    ["dictateSetup", words.dictate, keys("transcribe"), dictate],
    ["correctSetup", words.correct, words.underlines, correct],
    ["rewriteSetup", words.rewrite, keys("rewrite_selection"), rewrite],
  ] as const;
  return (
    <Frame
      at={3}
      onBack={onBack}
      primary={
        <Button variant="primary" size="lg" onClick={onDone}>
          {words.done}
        </Button>
      }
    >
      <Title>{words.readyTitle}</Title>
      <p className="m-0 mt-[4px] text-ink-2">{words.readySub}</p>
      <ul className="m-0 mt-[18px] list-none border-t border-line p-0">
        {rows.map(([to, name, detail, status]) => (
          <li
            key={to}
            className="flex items-center gap-[14px] border-b border-line py-[10px]"
          >
            <span className="min-w-0 flex-1">
              <b className="block">{name}</b>
              <span className="block text-small text-ink-2">{detail}</span>
            </span>
            <span
              className={`rounded-chip border px-[8px] font-mono text-label ${status === "off" ? "border-dashed border-line-strong text-ink-2" : "border-text"}`}
            >
              {state[status]}
            </span>
            <TextLink onClick={() => onSetUp(to)}>{words.setUp}</TextLink>
          </li>
        ))}
      </ul>
      <div className="mt-[14px] flex items-center justify-between gap-[12px]">
        <span>
          <b className="block text-small">{words.login}</b>
          <span className="block text-label text-ink-2">{words.loginSub}</span>
        </span>
        <SwitchTrack.Provider value={true}>
          <Switch
            ariaLabel={words.login}
            checked={atLogin}
            onChange={(v) => set({ atLogin: v })}
          />
        </SwitchTrack.Provider>
      </div>
    </Frame>
  );
};
