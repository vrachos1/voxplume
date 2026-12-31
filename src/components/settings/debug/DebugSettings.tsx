import React from "react";
import { useTranslation } from "react-i18next";
import { WordCorrectionThreshold } from "./WordCorrectionThreshold";
import { LogLevelSelector } from "./LogLevelSelector";
import { LiveLogViewer } from "./LiveLogViewer";
import { PasteDelay } from "./PasteDelay";
import { HoldThreshold } from "./HoldThreshold";
import { ReliablePasteToggle } from "./ReliablePaste";
import { RecordingBuffer } from "./RecordingBuffer";
import { LanguageDetectionWindow } from "./LanguageDetectionWindow";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { Page } from "../../ui/Page";
import { AlwaysOnMicrophone } from "../AlwaysOnMicrophone";
import { SoundPicker } from "../SoundPicker";
import { ClamshellMicrophoneSelector } from "../ClamshellMicrophoneSelector";
import { WhatsNewPreview } from "./WhatsNewPreview";
import { KeyboardDiagnostic } from "./KeyboardDiagnostic";
import { DebugRun, OnboardingPreview } from "./OnboardingPreview";
import type { OnboardingStep } from "../../onboarding/onboardingStore";

interface DebugSettingsProps {
  onPreviewOnboarding: (step: OnboardingStep) => void;
  onRunOnboarding: () => void;
  onRunModelMigration: () => void;
}

export const DebugSettings: React.FC<DebugSettingsProps> = ({
  onPreviewOnboarding,
  onRunOnboarding,
  onRunModelMigration,
}) => {
  const { t } = useTranslation();
  const row = { descriptionMode: "tooltip", grouped: true } as const;

  return (
    <Page
      title={t("settings.debug.title")}
      sub="For finding and fixing problems. Everyday settings are under Settings."
    >
      <div className="space-y-[22px]">
        <SettingsGroup title="Typing and timing">
          <PasteDelay {...row} />
          <PasteDelay
            {...row}
            settingKey="paste_delay_after_ms"
            labelKey="settings.debug.pasteDelayAfter.title"
            descriptionKey="settings.debug.pasteDelayAfter.description"
          />
          <ReliablePasteToggle {...row} />
          <HoldThreshold {...row} />
          <RecordingBuffer {...row} />
          <LanguageDetectionWindow {...row} />
          <WordCorrectionThreshold {...row} />
        </SettingsGroup>
        <SettingsGroup title="Microphone and sound">
          <AlwaysOnMicrophone {...row} />
          <ClamshellMicrophoneSelector {...row} />
          <SoundPicker
            label={t("settings.debug.soundTheme.label")}
            description={t("settings.debug.soundTheme.description")}
          />
        </SettingsGroup>
        <SettingsGroup title="Screens to look at again">
          <OnboardingPreview {...row} onPreview={onPreviewOnboarding} />
          <DebugRun {...row} run="onboardingRun" onRun={onRunOnboarding} />
          <DebugRun {...row} run="modelMigration" onRun={onRunModelMigration} />
          <WhatsNewPreview {...row} />
        </SettingsGroup>
        <SettingsGroup title="Logs">
          <LogLevelSelector grouped={true} />
          <LiveLogViewer {...row} />
          <KeyboardDiagnostic />
        </SettingsGroup>
      </div>
    </Page>
  );
};
