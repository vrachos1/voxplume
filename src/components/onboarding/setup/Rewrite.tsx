import React, { useEffect, useRef, useState } from "react";
import { commands, type WritingModel } from "@/bindings";
import { Button } from "../../ui/Button";
import { Switch, SwitchTrack } from "../../ui/Switch";
import { Keycaps } from "../../shared/Keycaps";
import { useSettings } from "@/hooks/useSettings";
import type { OSType } from "@/lib/utils/keyboard";
import { useOnboardingStore } from "../onboardingStore";
import { useTranslation } from "react-i18next";
import { WRITING_MODELS, gigabytes } from "@/lib/writingModels";
import { Choice, DownloadDialog, Frame, Title } from "./Frame";
import { useProgress } from "./Correct";
import { useShortcutsOn } from "./Dictate";
import { useSetupText } from "./text";

interface SetupProps {
  onBack: () => void;
  onNext: () => void;
  onCarryOn: () => void;
}

/** Which writing model rewrites, by how strong the computer is. */
export const RewriteSetup: React.FC<SetupProps> = ({
  onBack,
  onNext,
  onCarryOn,
}) => {
  const words = useSetupText();
  const { getSetting, updateSetting } = useSettings();
  const preview = useOnboardingStore((s) => s.preview);
  const [models, setModels] = useState<WritingModel[]>([]);
  const [id, setId] = useState("balanced");
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const progress = useProgress(busy);

  useEffect(() => {
    commands.listWritingModels().then((r) => {
      if (r.status !== "ok") return;
      setModels(r.data);
      const chosen = r.data.find((m) => m.chosen);
      if (chosen) setId(chosen.id);
    });
  }, []);

  const french = useTranslation().i18n.language.startsWith("fr");
  const picked = models.find((m) => m.id === id);
  const installed = picked?.installed;
  const size = picked ? gigabytes(picked.size_kb) : "";

  // Also fetches the runner if only that is missing.
  const get = async () => {
    if (preview) return onNext();
    setFailed(false);
    if (!installed) setBusy(true);
    const result = await commands.downloadWritingModel(id);
    if (result.status !== "ok") {
      setFailed(!/cancel/i.test(result.error));
      return;
    }
    setBusy(false);
    onNext();
  };

  return (
    <Frame
      at={2}
      onBack={onBack}
      over={
        busy ? (
          <DownloadDialog
            name={WRITING_MODELS[id].name}
            progress={progress}
            detail={size}
            failed={failed}
            onRetry={get}
            onCancel={() => {
              commands.cancelCheckingDownload();
              setBusy(false);
            }}
            onCarryOn={onCarryOn}
          />
        ) : null
      }
      primary={
        <Button variant="primary" size="lg" onClick={get}>
          {installed ? words.useIt : words.download.replace("{{size}}", size)}
        </Button>
      }
    >
      <Title>{words.writingTitle}</Title>
      <p className="m-0 mt-[4px] text-ink-2">{words.writingSub}</p>
      <div
        role="radiogroup"
        data-model-scroll
        className="mt-[14px] flex min-h-0 flex-1 flex-col gap-[6px] overflow-y-auto pe-[4px]"
      >
        {models.map((model) => (
          <Choice
            key={model.id}
            on={id === model.id}
            onPick={() => setId(model.id)}
            name={WRITING_MODELS[model.id].name}
            sub={WRITING_MODELS[model.id][french ? "fr" : "en"]}
            size={gigabytes(model.size_kb)}
          />
        ))}
      </div>
      <div className="mt-[18px] flex items-center justify-between gap-[12px]">
        <span>
          <b className="block text-small">{words.deepTitle}</b>
          <span className="block text-label text-ink-2">{words.deepSub}</span>
        </span>
        <SwitchTrack.Provider value={true}>
          <Switch
            ariaLabel={words.deepTitle}
            checked={getSetting("live_check_deep") ?? false}
            onChange={(v) => !preview && updateSetting("live_check_deep", v)}
          />
        </SwitchTrack.Provider>
      </div>
    </Frame>
  );
};

interface TryProps {
  os: OSType;
  onBack: () => void;
  onNext: () => void;
}

/** A first real rewrite of a line already selected. */
export const RewriteTry: React.FC<TryProps> = ({ os, onBack, onNext }) => {
  const words = useSetupText();
  const { getSetting } = useSettings();
  const binding =
    getSetting("bindings")?.rewrite_selection?.current_binding ?? "";
  const field = useRef<HTMLTextAreaElement>(null);
  useShortcutsOn();
  useEffect(() => {
    field.current?.focus({ preventScroll: true });
    field.current?.select();
  }, []);
  return (
    <Frame
      at={2}
      onBack={onBack}
      primary={
        <Button variant="primary" size="lg" onClick={onNext}>
          {words.continue}
        </Button>
      }
    >
      <Title>{words.rewriteTry}</Title>
      <p className="m-0 mt-[10px] flex items-center gap-[8px]">
        {words.rewriteTrySub}
        <Keycaps binding={binding} osType={os} />
      </p>
      <textarea
        ref={field}
        aria-label={words.rewriteTry}
        defaultValue={words.rewriteSample}
        className="cut-corner mt-[16px] min-h-0 flex-1 resize-none border border-line-strong bg-surface p-[18px] font-display text-[20px] text-text outline-none select-text focus:border-text"
      />
    </Frame>
  );
};
