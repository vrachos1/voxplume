// The tones and the user's own skills, one row each.

import { useEffect, useRef, useState, type ReactNode } from "react";
import { Trans, useTranslation } from "react-i18next";
import { commands, type LLMPrompt } from "@/bindings";
import { useSettings } from "../../../hooks/useSettings";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { Textarea } from "../../ui/Textarea";
import { Block, Page } from "../../ui/Page";
import { TryBox } from "../../ui/TryBox";
import { AppTones } from "./AppTones";

const TEXT = {
  used: "Tone used by the shortcut",
  create: "+ Your own",
  edit: "Edit this tone",
  close: "Close",
  try: "Try it",
  sample: "Type a sentence to see the tone",
  rewrite: "Rewrite",
};

/** What each built-in tone does, in one line. */
const ABOUT: Record<string, string> = {
  voxplume_fix_only: "Spelling, capitals and punctuation. Words stay yours.",
  voxplume_professional: "A polite message for work.",
  voxplume_friendly: "Warm and cheerful.",
  voxplume_shorter: "Half the words, same facts.",
  voxplume_bullets: "A short list.",
  voxplume_humanize: "Plain everyday English.",
};

export const TonesPanel: React.FC<{
  title: string;
  sub: string;
  end: ReactNode;
  card: ReactNode;
}> = ({ title, sub, end, card }) => {
  const editorRef = useRef<HTMLDivElement>(null);
  const { t } = useTranslation();
  const { getSetting, updateSetting, refreshSettings } = useSettings();
  // The id being edited, "new" for a new one.
  const [open, setOpen] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [text, setText] = useState("");
  const [error, setError] = useState("");

  const prompts = getSetting("post_process_prompts") || [];
  const chosen =
    getSetting("post_process_selected_prompt_id") || "voxplume_fix_only";

  // Below the list on a narrow window: bring the editor into view.
  useEffect(() => {
    if (open) editorRef.current?.scrollIntoView({ block: "nearest" });
  }, [open]);

  const show = (id: string | null, prompt?: LLMPrompt) => {
    setOpen(id);
    setName(prompt?.name ?? "");
    setText(prompt?.prompt ?? "");
    setError("");
  };

  const save = async () => {
    const done =
      open === "new"
        ? await commands.addPostProcessPrompt(name.trim(), text.trim())
        : await commands.updatePostProcessPrompt(
            open!,
            name.trim(),
            text.trim(),
          );
    if (done.status === "error") return setError(done.error);
    await refreshSettings();
    show(null);
  };

  const erase = async () => {
    const done = await commands.deletePostProcessPrompt(open!);
    if (done.status === "error") return setError(done.error);
    await refreshSettings();
    show(null);
  };

  const editor = (
    <div className="mt-2 space-y-2 border border-text p-3 text-sm">
      <Input
        type="text"
        value={name}
        onChange={(e) => setName(e.target.value)}
        placeholder={t(
          "settings.postProcessing.prompts.promptLabelPlaceholder",
        )}
        variant="compact"
      />
      <Textarea
        value={text}
        onChange={(e) => setText(e.target.value)}
        placeholder={t(
          "settings.postProcessing.prompts.promptInstructionsPlaceholder",
        )}
      />
      <p className="text-xs text-ink-3">
        <Trans
          i18nKey="settings.postProcessing.prompts.promptTip"
          components={{ code: <code /> }}
        />
      </p>
      {error && <p className="font-semibold">{error}</p>}
      <div className="flex gap-2">
        <Button
          size="sm"
          variant="primary"
          disabled={!name.trim() || !text.trim()}
          onClick={save}
        >
          {open === "new"
            ? t("settings.postProcessing.prompts.createPrompt")
            : t("settings.postProcessing.prompts.updatePrompt")}
        </Button>
        {open !== "new" && !open?.startsWith("voxplume_") && (
          <Button size="sm" variant="secondary" onClick={erase}>
            {t("settings.postProcessing.prompts.deletePrompt")}
          </Button>
        )}
        <Button size="sm" variant="secondary" onClick={() => show(null)}>
          {TEXT.close}
        </Button>
      </div>
    </div>
  );

  const tones = prompts.filter((p) => p.id.startsWith("voxplume_"));
  // A leftover rule for tidying dictation is not a tone, so it is not offered.
  const own = prompts.filter(
    (p) =>
      !p.id.startsWith("voxplume_") &&
      (p.id !== "default_improve_transcriptions" || p.id === chosen),
  );
  const current = prompts.find((p) => p.id === chosen);

  const pill = (prompt: LLMPrompt) => (
    <button
      key={prompt.id}
      type="button"
      role="radio"
      aria-checked={chosen === prompt.id}
      title={ABOUT[prompt.id]}
      onClick={() =>
        updateSetting("post_process_selected_prompt_id", prompt.id)
      }
      className={`cursor-pointer rounded-full border px-[14px] py-[6px] text-[13px] font-semibold ${
        chosen === prompt.id
          ? "border-text bg-text text-surface"
          : "border-line-strong"
      }`}
    >
      {prompt.name}
    </button>
  );

  return (
    <Page title={title} sub={sub} end={end}>
      {card}
      <Block label={TEXT.used} className="mt-[16px]">
        <div
          role="radiogroup"
          aria-label={TEXT.used}
          className="mt-[12px] flex flex-wrap gap-[8px]"
        >
          {tones.map(pill)}
          {own.map(pill)}
          <button
            type="button"
            onClick={() => show("new")}
            className="cursor-pointer rounded-full border border-dashed border-line-strong px-[14px] py-[6px] text-[13px] font-semibold text-ink-2"
          >
            {TEXT.create}
          </button>
        </div>
        {current && (
          <div className="mt-[12px] flex flex-wrap items-center justify-between gap-3 border-b border-line pb-[10px]">
            <span className="text-[13px] text-ink-2">
              {ABOUT[current.id] ?? current.prompt}
            </span>
            <Button
              size="sm"
              variant="secondary"
              onClick={() =>
                open === current.id ? show(null) : show(current.id, current)
              }
            >
              {TEXT.edit}
            </Button>
          </div>
        )}
      </Block>
      <div ref={editorRef}>{open && editor}</div>
      <Block label={TEXT.try} className="mt-[18px]">
        <TryBox
          label={TEXT.try}
          placeholder={TEXT.sample}
          action={TEXT.rewrite}
          run={async (words) => {
            const result = await commands.tryRewrite(words);
            return result.status === "ok" ? result.data : result.error;
          }}
        />
      </Block>
      <AppTones />
    </Page>
  );
};
