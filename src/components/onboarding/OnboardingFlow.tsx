import React, { useEffect, useLayoutEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type ChineseScript } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { useModelStore } from "@/stores/modelStore";
import {
  isChinese,
  type ChineseScriptChoice,
} from "@/lib/utils/languageSuggestions";
import {
  STEP_ORDER,
  clearOnboardingProgress,
  useOnboardingStore,
  type OnboardingStep,
} from "./onboardingStore";
import { usePermissions } from "./usePermissions";
import { useOnboardingModels } from "./useOnboardingModels";
import { Permissions } from "./screens/Permissions";
import { Welcome } from "./setup/Welcome";
import { Intro } from "./setup/Intro";
import { DictateSetup, DictateTry } from "./setup/Dictate";
import { CorrectSetup, CorrectTry } from "./setup/Correct";
import { RewriteSetup, RewriteTry } from "./setup/Rewrite";
import { Ready } from "./setup/Ready";

interface OnboardingFlowProps {
  /** Debug preview: inert (no prompts, downloads or setting writes). */
  preview?: boolean;
  /** The screen a preview opens on. */
  previewStep?: OnboardingStep;
  /** Called after the last screen, to show Settings. */
  onComplete: () => void;
}

// The backend's chinese_script values for the script picked in setup.
const SCRIPT_SETTING: Record<ChineseScriptChoice, ChineseScript> = {
  "zh-Hans": "simplified",
  "zh-Hant": "traditional_tw",
  "zh-HK": "traditional_hk",
};

/** First-run setup. Progress persists, so a relaunch or quit resumes. */
export const OnboardingFlow: React.FC<OnboardingFlowProps> = ({
  preview = false,
  previewStep,
  onComplete,
}) => {
  const { i18n } = useTranslation();
  const store = useOnboardingStore();
  const { settings, updateSetting } = useSettings();
  const permissions = usePermissions(preview);
  const os = useOsType();
  const models = useOnboardingModels(store.languages);
  const currentModel = useModelStore((s) => s.currentModel);
  const selectModel = useModelStore((s) => s.selectModel);
  const [writing, setWriting] = useState(false);

  // Select the picked model as soon as it's on disk, so trying it works.
  const picked = models.offered.find((m) => m.id === store.downloadId);
  const pickedInfo = picked && models.infoFor(picked);
  useEffect(() => {
    if (preview || !pickedInfo?.is_downloaded) return;
    if (currentModel !== pickedInfo.id) selectModel(pickedInfo.id);
  }, [
    preview,
    pickedInfo?.id,
    pickedInfo?.is_downloaded,
    currentModel,
    selectModel,
  ]);

  // The screens teach "hold, speak, let go", which this mode supports.
  const activation = settings?.shortcut_activation;
  useEffect(() => {
    if (preview || !activation || activation === "hold_or_toggle") return;
    updateSetting("shortcut_activation", "hold_or_toggle");
  }, [preview, activation]);

  // Before first paint so a preview never shows the saved step.
  useLayoutEffect(() => {
    store.reset(preview);
    if (preview && previewStep) store.set({ step: previewStep });
    return () => {
      if (preview) store.reset(false);
    };
    // Once per mount.
  }, []);

  // Restore the UI language a preview may have changed on Welcome.
  useEffect(() => {
    if (!preview) return;
    const before = i18n.language;
    return () => {
      if (i18n.language !== before) i18n.changeLanguage(before);
    };
  }, [preview]);

  const step = store.step;
  useEffect(() => {
    if (step !== "ready") return;
    commands.listWritingModels().then((r) => {
      if (r.status === "ok") setWriting(r.data.some((m) => m.chosen));
    });
  }, [step]);

  if (!permissions.checked) return null;

  const go = (to: OnboardingStep) =>
    store.set(
      to === store.returnTo ? { step: to, returnTo: null } : { step: to },
    );
  /** On to `to`, or back to the last screen after a detour from it. */
  const onward = (to: OnboardingStep) => go(store.returnTo ?? to);
  const back = (to: OnboardingStep) => () => go(store.returnTo ?? to);
  const needsPermissions = permissions.needed || store.welcomeBack;

  const saveLanguages = () => {
    if (preview) return;
    const { languages, script } = useOnboardingStore.getState();
    // The model's own Language stays as is; effective_language uses these.
    updateSetting("spoken_languages", languages);
    if (languages.some(isChinese))
      updateSetting("chinese_script", SCRIPT_SETTING[script]);
  };

  const finish = async () => {
    // Saved only now: each login item change posts a macOS notification.
    if (!preview) {
      await updateSetting("autostart_enabled", store.atLogin);
      await commands.completeOnboarding();
    }
    onComplete();
    // After Settings replaces the flow, so Welcome doesn't flash.
    if (!preview) clearOnboardingProgress();
  };

  switch (step) {
    case "welcome":
      return (
        <Welcome
          onStart={() => go(needsPermissions ? "permissions" : "dictate")}
        />
      );
    case "permissions":
      return (
        <Permissions
          permissions={permissions}
          onBack={back("welcome")}
          onContinue={() => go("dictate")}
        />
      );
    case "dictate":
      return (
        <Intro
          feature="dictate"
          onBack={back("welcome")}
          onLater={() => onward("correct")}
          onSetUp={() => go("dictateSetup")}
        />
      );
    case "dictateSetup":
      return (
        <DictateSetup
          models={models}
          onBack={back("dictate")}
          onSave={saveLanguages}
          onNext={() => go("dictateTry")}
          onCarryOn={() => onward("correct")}
        />
      );
    case "dictateTry":
      return (
        <DictateTry
          os={os}
          ready={preview || models.downloadState(picked).state === "ready"}
          onBack={() => go("dictateSetup")}
          onNext={() => onward("correct")}
        />
      );
    case "correct":
      return (
        <Intro
          feature="correct"
          onBack={back("dictate")}
          onLater={() => onward("rewrite")}
          onSetUp={() => go("correctSetup")}
        />
      );
    case "correctSetup":
      return (
        <CorrectSetup
          onBack={back("correct")}
          onNext={() => go("correctTry")}
        />
      );
    case "correctTry":
      return (
        <CorrectTry
          onBack={() => go("correctSetup")}
          onNext={() => onward("rewrite")}
        />
      );
    case "rewrite":
      return (
        <Intro
          feature="rewrite"
          onBack={back("correct")}
          onLater={() => onward("ready")}
          onSetUp={() => go("rewriteSetup")}
        />
      );
    case "rewriteSetup":
      return (
        <RewriteSetup
          onBack={back("rewrite")}
          onNext={() => go("rewriteTry")}
          onCarryOn={() => onward("ready")}
        />
      );
    case "rewriteTry":
      return (
        <RewriteTry
          os={os}
          onBack={() => go("rewriteSetup")}
          onNext={() => onward("ready")}
        />
      );
    default: {
      const dictation = models.downloadState(picked).state;
      return (
        <Ready
          os={os}
          dictate={
            dictation === "ready"
              ? "on"
              : dictation === "none" || dictation === "failed"
                ? "off"
                : "downloading"
          }
          correct={settings?.live_check ? "on" : "off"}
          rewrite={writing ? "on" : "off"}
          onSetUp={(to) => store.set({ step: to, returnTo: "ready" })}
          onBack={() => go("rewrite")}
          onDone={finish}
        />
      );
    }
  }
};
