import React, { useEffect, useState } from "react";
import { commands, type Issue, type Pack } from "@/bindings";
import { Button } from "../../ui/Button";
import { Switch, SwitchTrack } from "../../ui/Switch";
import { useTranslation } from "react-i18next";
import { Dropdown } from "../../ui/Dropdown";
import { InfoTooltip } from "../../ui/InfoTooltip";
import { TextLink } from "../../ui/TextLink";
import { Catches } from "../../shared/Catches";
import {
  allLanguages,
  firstOf,
  kindOf,
  kindsOf,
  languageName,
  packOf,
  sizeOf,
  usePacks,
  type Kind,
} from "@/lib/checkers";
import { useSettings } from "@/hooks/useSettings";
import { useOnboardingStore } from "../onboardingStore";
import { Choice, DownloadDialog, Frame, Title } from "./Frame";
import { useSetupText } from "./text";

/** Follows the one large download the backend runs at a time. */
export const useProgress = (busy: boolean) => {
  const [progress, setProgress] = useState(0);
  useEffect(() => {
    if (!busy) return setProgress(0);
    const id = setInterval(
      () => commands.checkingProgress().then((p) => setProgress(p / 100)),
      400,
    );
    return () => clearInterval(id);
  }, [busy]);
  return progress;
};

interface SetupProps {
  onBack: () => void;
  onNext: () => void;
}

const NAMES: Record<Kind, string> = {
  builtIn: "Built-in",
  tool: "LanguageTool",
  list: "Word list",
};

/** Which languages are written, and what checks each. */
export const CorrectSetup: React.FC<SetupProps> = ({ onBack, onNext }) => {
  const words = useSetupText();
  const ui = useTranslation().i18n.language;
  const { updateSetting } = useSettings();
  const preview = useOnboardingStore((s) => s.preview);
  const spoken = useOnboardingStore((s) => s.languages);
  const { packs, load } = usePacks();
  const [underline, setUnderline] = useState(true);
  const [picked, setPicked] = useState<Record<string, string>>({});
  const [extra, setExtra] = useState<string[] | null>(null);
  const [current, setCurrent] = useState<string | null>(null);
  const [fetching, setFetching] = useState<Pack | null>(null);
  const [failed, setFailed] = useState(false);
  const progress = useProgress(fetching?.id === "languagetool");

  const known = allLanguages(packs);
  // The languages spoken, until the user changes the list here.
  const mine = (
    extra ?? [...new Set(spoken.map((l) => l.split("-")[0]))]
  ).filter((code) => known.includes(code));
  const code = current && mine.includes(current) ? current : mine[0];
  // The best each language can get, English's needing no download.
  const valueOf = (l: string) =>
    picked[l] ?? firstOf(packs, l, kindsOf(packs, l)[0]);
  const missing = [
    ...new Map(
      mine
        .map((l) => packOf(packs, valueOf(l)))
        .filter((p): p is Pack => !!p && !p.installed)
        .map((p) => [p.id, p]),
    ).values(),
  ];
  const total = missing.reduce((sum, p) => sum + p.size_kb, 0);

  const save = async () => {
    await updateSetting(
      "checkers",
      Object.fromEntries(mine.map((l) => [l, valueOf(l)])),
    );
    await updateSetting("live_check", underline);
  };

  const turnOn = async () => {
    if (preview) return onNext();
    setFailed(false);
    for (const pack of missing) {
      setFetching(pack);
      const result = await commands.downloadCheckingPack(pack.id);
      if (result.status !== "ok") {
        // Cancel closes the dialog itself; anything else is shown in it.
        if (/cancel/i.test(result.error)) setFetching(null);
        else setFailed(true);
        return load();
      }
    }
    setFetching(null);
    await save();
    onNext();
  };

  return (
    <Frame
      at={1}
      onBack={onBack}
      note={
        total ? words.download.replace("{{size}}", sizeOf(total)) : undefined
      }
      over={
        fetching ? (
          <DownloadDialog
            name={fetching.name}
            progress={progress}
            detail={sizeOf(fetching.size_kb)}
            failed={failed}
            onRetry={turnOn}
            onCancel={() => {
              commands.cancelCheckingDownload();
              setFetching(null);
            }}
            onCarryOn={async () => {
              await save();
              onNext();
            }}
          />
        ) : null
      }
      primary={
        <Button
          variant="primary"
          size="lg"
          disabled={!mine.length}
          onClick={turnOn}
        >
          {words.turnOn}
        </Button>
      }
    >
      <Title>{words.languagesTitle}</Title>
      <p className="m-0 mt-[4px] text-ink-2">{words.languagesSub}</p>
      <div className="mt-[14px] flex flex-wrap items-center gap-[8px]">
        {mine.map((l) => (
          <button
            key={l}
            type="button"
            aria-pressed={l === code}
            onClick={() => setCurrent(l)}
            className={`cursor-pointer rounded-full border px-[14px] py-[3px] text-small font-semibold ${
              l === code
                ? "border-text bg-text text-background"
                : "border-line-strong"
            }`}
          >
            {languageName(l, ui)}
          </button>
        ))}
        <Dropdown
          tone="neutral"
          placeholder={words.addLanguage}
          selectedValue={null}
          onSelect={(l) => {
            setExtra([...mine, l]);
            setCurrent(l);
          }}
          options={known
            .filter((l) => !mine.includes(l))
            .map((l) => ({ value: l, label: languageName(l, ui) }))
            .sort((a, b) => a.label.localeCompare(b.label))}
        />
      </div>
      {code && (
        <>
          <p className="m-0 mt-[18px] mb-[8px] text-small text-ink-2">
            {words.whatChecks.replace("{{language}}", languageName(code, ui))}
          </p>
          <div role="radiogroup" className="flex flex-col gap-[6px]">
            {kindsOf(packs, code).map((kind) => {
              const value = firstOf(packs, code, kind);
              const pack = packOf(packs, value);
              return (
                <Choice
                  key={kind}
                  on={kindOf(valueOf(code)) === kind}
                  onPick={() => setPicked((p) => ({ ...p, [code]: value }))}
                  name={NAMES[kind]}
                  sub={
                    kind === "builtIn"
                      ? words.builtInSub
                      : kind === "tool"
                        ? words.toolSub
                        : words.listSub
                  }
                  size={pack && !pack.built_in ? sizeOf(pack.size_kb) : "0 MB"}
                >
                  <Catches kind={kind} />
                </Choice>
              );
            })}
          </div>
          {mine.length > 1 && (
            <div className="mt-[8px]">
              <TextLink
                onClick={() => setExtra(mine.filter((l) => l !== code))}
              >
                {words.dropLanguage.replace(
                  "{{language}}",
                  languageName(code, ui),
                )}
              </TextLink>
            </div>
          )}
        </>
      )}
      <div className="mt-auto flex items-center justify-between gap-[12px] pb-[4px]">
        <b className="flex items-center gap-[6px] text-small">
          {words.underline}
          <InfoTooltip text={words.underlineSub} />
        </b>
        <SwitchTrack.Provider value={true}>
          <Switch
            ariaLabel={words.underline}
            checked={underline}
            onChange={setUnderline}
          />
        </SwitchTrack.Provider>
      </div>
    </Frame>
  );
};

const SAMPLE = "I will send you the the notes tommorow morning.";

/** A first try with the real checker: edit the text, click a marked word. */
export const CorrectTry: React.FC<SetupProps> = ({ onBack, onNext }) => {
  const words = useSetupText();
  const { getSetting } = useSettings();
  // The checker picked a moment ago; the built-in one needs no download.
  const id = (getSetting("checkers")?.en ?? "harper-us").split(":")[0];
  const [text, setText] = useState(SAMPLE);
  const [found, setFound] = useState<{ text: string; issues: Issue[] }>();
  const [error, setError] = useState("");

  useEffect(() => {
    let current = true;
    const wait = setTimeout(async () => {
      const result = await commands.checkText(id, text);
      if (!current) return;
      if (result.status !== "ok") return setError(result.error);
      setError("");
      setFound({ text, issues: result.data });
    }, 300);
    return () => {
      current = false;
      clearTimeout(wait);
    };
  }, [id, text]);

  const issues = found?.text === text ? found.issues : [];
  const clean = found?.text === text && !issues.length;
  const fix = (issue: Issue) => {
    let start = issue.start;
    const word = issue.suggestions[0];
    // Removing words takes the space before them too.
    if (!word && text[start - 1] === " ") start -= 1;
    setText(
      text.slice(0, start) + word + text.slice(issue.start + issue.length),
    );
  };

  const parts: React.ReactNode[] = [];
  let at = 0;
  issues.forEach((issue) => {
    if (issue.start < at || !issue.suggestions.length) return;
    parts.push(text.slice(at, issue.start));
    at = issue.start + issue.length;
    parts.push(
      <button
        key={issue.start}
        type="button"
        onClick={() => fix(issue)}
        title={issue.message}
        className="cursor-pointer whitespace-pre underline decoration-correction decoration-2 underline-offset-[6px]"
      >
        {text.slice(issue.start, at)}
      </button>,
    );
  });
  parts.push(text.slice(at));

  return (
    <Frame
      at={1}
      onBack={onBack}
      primary={
        <Button variant="primary" size="lg" onClick={onNext}>
          {words.continue}
        </Button>
      }
    >
      <Title>{words.fixTitle}</Title>
      <p className="m-0 mt-[4px] text-ink-2" role="status">
        {error || (clean ? words.fixed : words.fixSub)}
      </p>
      <textarea
        spellCheck={false}
        aria-label={words.fixTitle}
        value={text}
        onChange={(e) => setText(e.target.value)}
        className="cut-corner mt-[16px] h-[90px] resize-none border border-line-strong bg-surface p-[14px] font-display text-[18px] text-text outline-none select-text focus:border-text"
      />
      <p className="m-0 mt-[12px] min-h-0 flex-1 overflow-y-auto whitespace-pre-wrap font-display text-[20px] leading-[1.8]">
        {parts}
      </p>
    </Frame>
  );
};
