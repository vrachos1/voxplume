/* eslint-disable i18next/no-literal-string -- this page is not yet translated */
import { useState } from "react";
import type { Word } from "@/bindings";
import { isComposingKeyEvent } from "../../../lib/utils/keyboard";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { Switch } from "../../ui/Switch";
import { clean } from "./words";

const GROUPS = [
  ["", "Just a word"],
  ["name", "Name or place"],
  ["app", "App or tool"],
];

/** One word: its spelling, what it is heard as, and where it counts. */
export const WordEditor: React.FC<{
  word: Word;
  onSave: (word: Word) => void;
  onDelete?: () => void;
}> = ({ word, onSave, onDelete }) => {
  const [draft, setDraft] = useState(word);
  const [form, setForm] = useState("");
  const forms = draft.heard_as ?? [];
  // A form still being typed is saved with the rest.
  const withForm = clean(form) ? [...forms, clean(form)] : forms;

  const addForm = () => {
    setDraft({ ...draft, heard_as: withForm });
    setForm("");
  };
  const save = () => {
    if (clean(draft.word)) {
      onSave({ ...draft, word: clean(draft.word), heard_as: withForm });
    }
  };
  const flag = (label: string, on: boolean, change: (on: boolean) => void) => (
    <div className="flex items-center justify-between gap-3 border-b border-line py-[7px] font-semibold">
      <span>{label}</span>
      <Switch checked={on} onChange={change} ariaLabel={label} />
    </div>
  );

  return (
    <div className="border border-line bg-surface px-[14px] py-[12px]">
      <label className="flex flex-col gap-1 text-[12.5px] text-ink-2">
        Word
        <Input
          type="text"
          className="w-full"
          value={draft.word}
          onChange={(e) => setDraft({ ...draft, word: e.target.value })}
        />
      </label>
      <div className="mt-[10px] text-[12.5px] text-ink-2">Heard as</div>
      <div className="mt-[6px] flex flex-wrap items-center gap-[6px]">
        {forms.map((heard) => (
          <button
            key={heard}
            type="button"
            aria-label={`Remove ${heard}`}
            className="cursor-pointer rounded-full border border-line-strong px-[11px] py-[3px] text-[12.5px] font-semibold"
            onClick={() =>
              setDraft({
                ...draft,
                heard_as: forms.filter((other) => other !== heard),
              })
            }
          >
            {heard} ×
          </button>
        ))}
        <Input
          type="text"
          variant="compact"
          className="w-[130px]"
          aria-label="Another way it is heard"
          placeholder="+ another"
          value={form}
          onChange={(e) => setForm(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !isComposingKeyEvent(e.nativeEvent))
              addForm();
          }}
        />
      </div>
      <div className="mt-[10px] flex flex-wrap gap-[6px]">
        {GROUPS.map(([value, label]) => (
          <button
            key={value}
            type="button"
            aria-pressed={(draft.group ?? "") === value}
            className={`cursor-pointer rounded-full border px-[11px] py-[3px] text-[12.5px] font-semibold ${
              (draft.group ?? "") === value
                ? "border-text bg-text text-surface"
                : "border-line-strong"
            }`}
            onClick={() => setDraft({ ...draft, group: value })}
          >
            {label}
          </button>
        ))}
      </div>
      <div className="mt-[8px]">
        {flag("Use it when dictating", !draft.skip_dictation, (on) =>
          setDraft({ ...draft, skip_dictation: !on }),
        )}
        {flag("Never underline it", !draft.may_mark, (on) =>
          setDraft({ ...draft, may_mark: !on }),
        )}
      </div>
      <div className="mt-[12px] flex gap-2">
        <Button size="sm" disabled={!clean(draft.word)} onClick={save}>
          Save
        </Button>
        {onDelete && (
          <Button size="sm" variant="danger" onClick={onDelete}>
            Delete
          </Button>
        )}
      </div>
    </div>
  );
};
