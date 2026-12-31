import React, { useEffect, useRef, useState } from "react";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { useTranslation } from "react-i18next";
import { ShowOverlay } from "../ShowOverlay";
import { ModelUnloadTimeoutSetting } from "../ModelUnloadTimeout";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { StartHidden } from "../StartHidden";
import { AutostartToggle } from "../AutostartToggle";
import { ShowTrayIcon } from "../ShowTrayIcon";
import { PasteMethodSetting } from "../PasteMethod";
import { TypingToolSetting } from "../TypingTool";
import { ClipboardHandlingSetting } from "../ClipboardHandling";
import { AutoSubmit } from "../AutoSubmit";
import { PostProcessingToggle } from "../PostProcessingToggle";
import { AppendTrailingSpace } from "../AppendTrailingSpace";
import { ExperimentalToggle } from "../ExperimentalToggle";
import { AppLanguageSelector } from "../AppLanguageSelector";
import { ThemeSelector } from "../ThemeSelector";
import { AudioFeedback } from "../AudioFeedback";
import { OutputDeviceSelector } from "../OutputDeviceSelector";
import { VolumeSlider } from "../VolumeSlider";
import { Disclosure } from "../../ui/Disclosure";
import { Page } from "../../ui/Page";
import { SwitchTrack } from "../../ui/Switch";
import { ShortcutInput } from "../ShortcutInput";
import { useSettings } from "../../../hooks/useSettings";
import { KeyboardImplementationSelector } from "../debug/KeyboardImplementationSelector";
import { VoiceActivityDetection } from "../VoiceActivityDetection";
import { LongFormChunking } from "../LongFormChunking";
import { LanguageDetection } from "../LanguageDetection";
import { AccelerationSelector } from "../AccelerationSelector";
import { LazyStreamClose } from "../LazyStreamClose";
import { AirPodsMode } from "../AirPodsMode";
import { VadBackendSelector } from "../VadBackendSelector";

const EXPERT = "Expert options";
const SEARCH = "Search settings";
const SETUP = "First-time setup";
const RUN = "Run again";
const KEYS = "All your keys";
const TYPING = "Typing into other apps";

/** Hides the rows that do not contain what is searched for. */
const useRowSearch = (query: string) => {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const wanted = query.trim().toLowerCase();
    box.current?.querySelectorAll("section").forEach((section) => {
      let shown = 0;
      section.querySelectorAll(":scope > div:last-child > *").forEach((row) => {
        const match =
          !wanted || row.textContent?.toLowerCase().includes(wanted);
        (row as HTMLElement).hidden = !match;
        if (match) shown++;
      });
      section.hidden = shown === 0;
    });
  });
  return box;
};

export const AdvancedSettings: React.FC<{ onRunSetup: () => void }> = ({
  onRunSetup,
}) => {
  const [query, setQuery] = useState("");
  const box = useRowSearch(query);
  const { t } = useTranslation();
  const { getSetting, audioFeedbackEnabled } = useSettings();
  const experimentalEnabled = getSetting("experimental_enabled") || false;

  return (
    <SwitchTrack.Provider value={true}>
      <Page
        className="page-settings"
        title={t("sidebar.settings")}
        sub="Your shortcuts, how VoxPlume starts and how it types."
      >
        <Input
          type="search"
          className="mb-[14px] w-full"
          aria-label={SEARCH}
          placeholder={SEARCH}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="space-y-6" ref={box}>
          <SettingsGroup title={KEYS}>
            <ShortcutInput shortcutId="transcribe" grouped={true} />
            <ShortcutInput shortcutId="rewrite_selection" grouped={true} />
            <ShortcutInput shortcutId="suggest_word" grouped={true} />
            <ShortcutInput shortcutId="paste_last" grouped={true} />
          </SettingsGroup>
          <SettingsGroup title={t("settings.advanced.groups.app")}>
            <AppLanguageSelector descriptionMode="tooltip" grouped={true} />
            <ThemeSelector descriptionMode="tooltip" grouped={true} />
            <AutostartToggle descriptionMode="tooltip" grouped={true} />
            <StartHidden descriptionMode="tooltip" grouped={true} />
            <ShowTrayIcon descriptionMode="tooltip" grouped={true} />
            <ShowOverlay descriptionMode="tooltip" grouped={true} />
            <div className="flex min-h-[52px] items-center justify-between gap-3 py-2">
              <span className="text-[14px] font-semibold">{SETUP}</span>
              <Button size="sm" variant="secondary" onClick={onRunSetup}>
                {RUN}
              </Button>
            </div>
          </SettingsGroup>
          <SettingsGroup title={t("settings.sound.title")}>
            <AudioFeedback descriptionMode="tooltip" grouped={true} />
            <OutputDeviceSelector
              descriptionMode="tooltip"
              grouped={true}
              disabled={!audioFeedbackEnabled}
            />
            <VolumeSlider disabled={!audioFeedbackEnabled} />
          </SettingsGroup>
          <SettingsGroup title={TYPING}>
            <PasteMethodSetting descriptionMode="tooltip" grouped={true} />
            <TypingToolSetting descriptionMode="tooltip" grouped={true} />
            <ClipboardHandlingSetting
              descriptionMode="tooltip"
              grouped={true}
            />
            <AutoSubmit descriptionMode="tooltip" grouped={true} />
            <AppendTrailingSpace descriptionMode="tooltip" grouped={true} />
          </SettingsGroup>
          <Disclosure title={EXPERT}>
            <SettingsGroup title={t("settings.advanced.groups.transcription")}>
              <VoiceActivityDetection
                descriptionMode="tooltip"
                grouped={true}
              />
              <LongFormChunking descriptionMode="tooltip" grouped={true} />
              <ModelUnloadTimeoutSetting
                descriptionMode="tooltip"
                grouped={true}
              />
              <ExperimentalToggle descriptionMode="tooltip" grouped={true} />
            </SettingsGroup>
            {experimentalEnabled && (
              <SettingsGroup title={t("settings.advanced.groups.experimental")}>
                <PostProcessingToggle
                  descriptionMode="tooltip"
                  grouped={true}
                />
                <KeyboardImplementationSelector
                  descriptionMode="tooltip"
                  grouped={true}
                />
                <AccelerationSelector
                  descriptionMode="tooltip"
                  grouped={true}
                />
                <LazyStreamClose descriptionMode="tooltip" grouped={true} />
                <AirPodsMode descriptionMode="tooltip" grouped={true} />
                <VadBackendSelector descriptionMode="tooltip" grouped={true} />
                <LanguageDetection descriptionMode="tooltip" grouped={true} />
              </SettingsGroup>
            )}
          </Disclosure>
        </div>
      </Page>
    </SwitchTrack.Provider>
  );
};
