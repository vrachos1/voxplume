import React, { useState } from "react";
import { type } from "@tauri-apps/plugin-os";
import { MicrophoneSelector } from "../MicrophoneSelector";
import { ChannelSelector } from "../ChannelSelector";
import { ShortcutInput } from "../ShortcutInput";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { ShortcutActivationSetting } from "../ShortcutActivation";
import { useSettings } from "../../../hooks/useSettings";
import { LiveTyping } from "../LiveTyping";
import { ModelSettingsCard } from "./ModelSettingsCard";
import { PreferredLanguages } from "../PreferredLanguages";
import { ChineseScriptSetting } from "../ChineseScript";
import { SecondModel } from "../SecondModel";
import { CleanUp } from "./CleanUp";
import { OtherSound } from "./OtherSound";
import { SpeechModel } from "./SpeechModel";
import { ModelsSettings } from "../models/ModelsSettings";
import { BackupMicrophone, DictateExtras } from "./DictateExtras";
import { TypedExtras } from "./TypedExtras";
import { TryBox } from "../../ui/TryBox";
import { commands } from "@/bindings";
import { Button } from "../../ui/Button";
import { Page } from "../../ui/Page";
import { isChinese } from "@/lib/utils/languageSuggestions";

const TEXT = {
  title: "Dictate",
  intro: (keys: string) =>
    `Press ${keys} in any text box and talk. Your voice never leaves this computer.`,
  model: "Model",
  start: "Start",
  typed: "What gets typed",
  handsFree: "More ways to work",
  aloud: "Say it and it is filled in",
  speaking: "While I speak",
  second: "Second model and languages",
  open: "Open",
  close: "Close",
  try: "Preview",
  sample: "Try: um it costs twenty five dollars",
};

export const GeneralSettings: React.FC = () => {
  const { getSetting } = useSettings();
  const [more, setMore] = useState(false);
  const [browsing, setBrowsing] = useState(false);
  const keys = (getSetting("bindings")?.transcribe?.current_binding ?? "")
    .split("+")
    .map((k) => k.charAt(0).toUpperCase() + k.slice(1))
    .join("+");
  const isLinux = type() === "linux";
  // Only for Chinese speakers, or anyone who already picked a script.
  const speaksChinese =
    (getSetting("spoken_languages") ?? []).some(isChinese) ||
    (getSetting("chinese_script") ?? "as_transcribed") !== "as_transcribed";
  if (browsing) {
    return (
      <ModelsSettings
        onBack={() => setBrowsing(false)}
        onChangeLanguages={() => {
          setBrowsing(false);
          setMore(true);
        }}
      />
    );
  }

  return (
    <Page title={TEXT.title} sub={TEXT.intro(keys)}>
      <SettingsGroup title={TEXT.model}>
        <SpeechModel onBrowse={() => setBrowsing(true)} />
      </SettingsGroup>
      <div className="mt-[18px]">
        <SettingsGroup title={TEXT.start}>
          <ShortcutInput shortcutId="transcribe" grouped={true} />
          <ShortcutActivationSetting descriptionMode="tooltip" grouped={true} />
          {/* Cancel shortcut remains hidden on Linux because of dynamic shortcut instability. */}
          {!isLinux && <ShortcutInput shortcutId="cancel" grouped={true} />}
          <ShortcutInput shortcutId="paste_last" grouped={true} />
        </SettingsGroup>
      </div>
      <div className="mt-[18px]">
        <SettingsGroup title={TEXT.typed}>
          <CleanUp />
          <LiveTyping />
          <TryBox
            label={TEXT.try}
            placeholder={TEXT.sample}
            action={TEXT.try}
            run={commands.tidyPreview}
          />
        </SettingsGroup>
      </div>
      <div className="mt-[18px]">
        <SettingsGroup title={TEXT.aloud}>
          <TypedExtras />
        </SettingsGroup>
      </div>
      <div className="mt-[18px]">
        <SettingsGroup title={TEXT.handsFree}>
          <DictateExtras />
        </SettingsGroup>
      </div>
      <div className="mt-[18px]">
        <SettingsGroup title={TEXT.speaking}>
          <MicrophoneSelector descriptionMode="tooltip" grouped={true} />
          <BackupMicrophone />
          <OtherSound />
          <div className="flex min-h-[52px] items-center justify-between gap-3 py-2">
            <span className="text-[14px] font-semibold">{TEXT.second}</span>
            <Button
              size="sm"
              variant="secondary"
              aria-expanded={more}
              onClick={() => setMore(!more)}
            >
              {more ? TEXT.close : TEXT.open}
            </Button>
          </div>
          {more && (
            <div className="ms-[14px] border-s border-line ps-[14px]">
              <SecondModel />
              <ChannelSelector descriptionMode="tooltip" grouped={true} />
              <PreferredLanguages descriptionMode="tooltip" grouped={true} />
              {speaksChinese && (
                <ChineseScriptSetting
                  descriptionMode="tooltip"
                  grouped={true}
                />
              )}
              <ModelSettingsCard />
            </div>
          )}
        </SettingsGroup>
      </div>
    </Page>
  );
};
