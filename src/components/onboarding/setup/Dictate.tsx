import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Lock, Plus } from "lucide-react";
import { commands } from "@/bindings";
import { Button } from "../../ui/Button";
import { Switch, SwitchTrack } from "../../ui/Switch";
import { TextLink } from "../../ui/TextLink";
import { CapturedKeys, Keycaps } from "../../shared/Keycaps";
import {
  LanguageChip,
  LanguageOptions,
  LanguageSearchField,
  useLanguagePicker,
} from "../../shared/LanguagePicker";
import {
  ModelTable,
  useModelFilters,
  type TableSection,
} from "../../shared/modelTable/ModelTable";
import { ModelTableRow } from "../../shared/modelTable/ModelTableRow";
import { toTableModel } from "../../shared/modelTable/tableModel";
import type { TableModel } from "../../shared/modelTable/context";
import { CAPABILITIES } from "../../shared/modelTable/capabilities";
import { Radio } from "../../ui/Radio";
import { useSettings } from "@/hooks/useSettings";
import { useShortcutCapture } from "@/hooks/useShortcutCapture";
import { useModelStore } from "@/stores/modelStore";
import { formatModelSize } from "@/lib/utils/format";
import { CHINESE_SCRIPTS, isChinese } from "@/lib/utils/languageSuggestions";
import type { ModelRow } from "@/lib/models/catalog";
import type { OSType } from "@/lib/utils/keyboard";
import { useOnboardingStore } from "../onboardingStore";
import { useDownloadWords } from "../DownloadStatus";
import { downloadPick } from "../downloadPick";
import type { useOnboardingModels } from "../useOnboardingModels";
import { DownloadDialog, Frame, Title } from "./Frame";
import { useSetupText } from "./text";

type Models = ReturnType<typeof useOnboardingModels>;

/** The languages spoken, as chips; the full picker opens under them. */
const Languages = () => {
  const words = useSetupText();
  const { t } = useTranslation();
  const { languages, script, set } = useOnboardingStore();
  const [open, setOpen] = useState(false);
  const picker = useLanguagePicker({
    languages,
    keepOne: true,
    onChange: (next) => set({ languages: next }),
  });
  return (
    <div className="relative mt-[10px] flex flex-none flex-wrap items-center gap-[6px]">
      {languages.map((code) => (
        <LanguageChip
          key={code}
          code={code}
          removeLabel={t("languagePicker.remove", {
            language: picker.nameOf(code),
          })}
          onRemove={() => picker.toggle(code)}
          locked={!picker.removable}
        />
      ))}
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        className="flex h-[28px] cursor-pointer items-center gap-[4px] rounded-control border border-dashed border-line-strong px-[10px] text-small text-ink-2 hover:text-text"
      >
        <Plus size={13} aria-hidden="true" />
        {words.addLanguage}
      </button>
      {languages.some(isChinese) &&
        CHINESE_SCRIPTS.map((s) => (
          <button
            key={s.id}
            type="button"
            aria-pressed={script === s.id}
            onClick={() => set({ script: s.id })}
            className={`h-[28px] cursor-pointer rounded-control border px-[10px] text-small ${script === s.id ? "border-text" : "border-line text-ink-2"}`}
          >
            <span lang={s.lang} className="font-cjk-subset">
              {s.native}
            </span>
          </button>
        ))}
      {open && (
        <div
          onKeyDown={(e) => e.key === "Escape" && setOpen(false)}
          className="absolute inset-x-0 top-full z-30 mt-[6px] rounded-card border border-text bg-background"
        >
          <LanguageSearchField
            picker={picker}
            className="border-b border-line"
          />
          <div className="grid max-h-[220px] grid-cols-3 content-start gap-[2px] overflow-y-auto p-[6px]">
            <LanguageOptions
              picker={picker}
              noMatch={t("onboarding.welcome.noMatch", {
                query: picker.query,
              })}
              emptyClassName="p-[16px]"
            />
          </div>
          <div className="flex justify-end border-t border-line p-[6px]">
            <Button variant="secondary" onClick={() => setOpen(false)}>
              {words.done}
            </Button>
          </div>
        </div>
      )}
    </div>
  );
};

interface SetupProps {
  models: Models;
  onBack: () => void;
  /** Saves languages and starts the download; false if nothing to start. */
  onSave: () => void;
  onNext: () => void;
  /** Leave the download running and go on to the next feature. */
  onCarryOn: () => void;
}

/** Every speech model on offer, and live dictation. */
export const DictateSetup: React.FC<SetupProps> = ({
  models,
  onBack,
  onSave,
  onNext,
  onCarryOn,
}) => {
  const words = useSetupText();
  const downloadWords = useDownloadWords();
  const { t } = useTranslation();
  const { getSetting, updateSetting } = useSettings();
  const { modelId, downloadId, preview, set } = useOnboardingStore();
  const { filters, setFilters, matches } = useModelFilters();
  // The dialog shows only for a download started from this visit.
  const [waiting, setWaiting] = useState(false);

  const { picks, groups, offered, grading } = models;
  const pick = picks.find((p) => p.role === "pick") ?? picks[0];
  const selectedId = modelId ?? downloadId ?? pick?.model.id ?? null;
  const selected = offered.find((m) => m.id === selectedId) ?? pick?.model;
  const info = selected && models.infoFor(selected);
  const state = models.downloadState(selected);
  const onDisk = state.state === "ready" || (!preview && !!info?.is_downloaded);
  const live = !!selected?.capabilities[CAPABILITIES.preview.flag];

  useEffect(() => {
    if (waiting && state.state === "ready") onNext();
  }, [waiting, state.state]);

  const start = () => {
    if (!selected) return;
    onSave();
    if (!preview) downloadPick(models, selected.id, downloadId);
    set({ modelId: selected.id, downloadId: selected.id });
    if (onDisk) onNext();
    else setWaiting(true);
  };

  const cancel = () => {
    if (info && !preview) useModelStore.getState().cancelDownload(info.id);
    set({ downloadId: null, downloadFailed: false });
    setWaiting(false);
  };

  const entries = (rows: ModelRow[]): TableModel[] =>
    rows
      .flatMap((row) => {
        const found = models.infoFor(row.model);
        return found ? [{ ...toTableModel(found, t), id: row.model.id }] : [];
      })
      .filter(matches);
  const sections: TableSection[] = [
    {
      key: "fits",
      label: t("onboarding.model.model"),
      rows: entries([...groups.picks, ...groups.others]),
    },
    {
      key: "partial",
      label: t("modelTable.missingLanguage"),
      rows: entries(groups.partial),
    },
  ].filter((s) => s.rows.length);

  const dialog = () => {
    if (!waiting || !selected) return null;
    const detail =
      state.state === "downloading"
        ? (() => {
            const { done, total } = downloadWords.sizes(state, info?.size_mb);
            return `${done} / ${total}`;
          })()
        : words.checking;
    return (
      <DownloadDialog
        name={selected.name}
        progress={
          state.state === "downloading"
            ? state.progress
            : state.state === "checking"
              ? 1
              : 0
        }
        detail={detail}
        failed={state.state === "failed"}
        onRetry={start}
        onCancel={cancel}
        onCarryOn={onCarryOn}
      />
    );
  };

  return (
    <Frame
      at={0}
      onBack={onBack}
      over={dialog()}
      primary={
        <Button
          variant="primary"
          size="lg"
          disabled={!selected}
          onClick={start}
        >
          {onDisk
            ? words.continue
            : words.download.replace(
                "{{size}}",
                formatModelSize(info?.size_mb),
              )}
        </Button>
      }
    >
      <Title>{words.speechTitle}</Title>
      <Languages />
      <div className="mt-[10px] flex min-h-0 flex-1 flex-col">
        <ModelTable
          grading={grading}
          filters={filters}
          setFilters={setFilters}
          sections={sections}
          renderRow={(entry) => {
            const on = entry.id === selectedId;
            return (
              <ModelTableRow
                key={entry.id}
                entry={entry}
                selected={on}
                mark={<Radio checked={on} />}
                onActivate={() => set({ modelId: entry.id })}
              />
            );
          }}
        />
      </div>
      <div className="mt-[10px] flex flex-none items-center justify-between gap-[12px]">
        <span>
          <b className="block text-small">{words.liveTitle}</b>
          <span className="block text-label text-ink-2">
            {live ? words.liveSub : words.liveNo}
          </span>
        </span>
        <SwitchTrack.Provider value={true}>
          <Switch
            ariaLabel={words.liveTitle}
            checked={live && (getSetting("live_typing") ?? false)}
            disabled={!live}
            onChange={(v) => !preview && updateSetting("live_typing", v)}
          />
        </SwitchTrack.Provider>
      </div>
    </Frame>
  );
};

/** Global shortcuts run only once set up; the first run needs them early. */
export const useShortcutsOn = () => {
  const preview = useOnboardingStore((s) => s.preview);
  useEffect(() => {
    if (preview) return;
    commands.initializeEnigo().catch(console.error);
    commands.initializeShortcuts().catch(console.error);
  }, [preview]);
};

interface TryProps {
  os: OSType;
  ready: boolean;
  onBack: () => void;
  onNext: () => void;
}

/** A real first dictation into a box on this screen. */
export const DictateTry: React.FC<TryProps> = ({
  os,
  ready,
  onBack,
  onNext,
}) => {
  const words = useSetupText();
  const { getSetting } = useSettings();
  const preview = useOnboardingStore((s) => s.preview);
  const binding = getSetting("bindings")?.transcribe?.current_binding ?? "";
  const field = useRef<HTMLTextAreaElement>(null);
  const capture = useShortcutCapture("transcribe", os, {
    inert: preview,
    escapeCancels: true,
    onDone: () => field.current?.focus(),
  });
  useShortcutsOn();
  useEffect(() => field.current?.focus({ preventScroll: true }), []);

  return (
    <Frame
      at={0}
      onBack={onBack}
      primary={
        <Button variant="primary" size="lg" onClick={onNext}>
          {words.continue}
        </Button>
      }
    >
      <Title>{words.sayTitle}</Title>
      <p className="m-0 mt-[10px] flex flex-wrap items-center gap-[8px]">
        {words.hold}
        {capture.capturing ? (
          <CapturedKeys partial={capture.partial} osType={os} />
        ) : (
          <Keycaps binding={binding} osType={os} />
        )}
        {capture.capturing ? words.pressNewKeys : words.speak}
        <TextLink onClick={capture.start}>{words.changeKeys}</TextLink>
      </p>
      <textarea
        ref={field}
        aria-label={words.sayTitle}
        placeholder={ready ? words.wordsHere : words.downloadingState + "…"}
        className="cut-corner mt-[16px] min-h-0 flex-1 resize-none border border-line-strong bg-surface p-[18px] font-display text-[20px] text-text outline-none select-text placeholder:text-ink-3 focus:border-text"
      />
      <p className="m-0 mt-[10px] flex items-center gap-[8px] text-small text-ink-2">
        <Lock size={13} aria-hidden="true" />
        {words.stays}
      </p>
    </Frame>
  );
};
