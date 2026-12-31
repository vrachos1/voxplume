/* eslint-disable i18next/no-literal-string -- names of checkers and pages not yet translated */
import { useState } from "react";
import type { Pack } from "@/bindings";
import {
  firstOf,
  kindOf,
  kindsOf,
  languageName,
  packOf,
  sizeOf,
  type Kind,
} from "@/lib/checkers";
import { installLabel, usePackStore } from "../../../stores/packStore";
import { Tag } from "../../shared/Tag";
import { Button } from "../../ui/Button";
import { Page } from "../../ui/Page";

const NAME: Record<Kind, string> = {
  builtIn: "Built-in",
  tool: "LanguageTool",
  list: "Word list",
};
const MEMORY: Record<Kind, string> = {
  builtIn: "Very little",
  tool: "About 0.5 GB",
  list: "Very little",
};

interface Props {
  code: string;
  packs: Pack[];
  current: string | undefined;
  onUse: (value: string) => void;
  onDrop?: () => void;
  onBack: () => void;
}

/** The three kinds of checker side by side, for one language. */
export const CheckerView = ({
  code,
  packs,
  current,
  onUse,
  onDrop,
  onBack,
}: Props) => {
  const { queue, percent, errors, install, remove } = usePackStore();
  const kinds = kindsOf(packs, code);
  const [kind, setKind] = useState<Kind>(
    current ? kindOf(current) : (kinds[0] ?? "list"),
  );
  const value =
    current && kindOf(current) === kind ? current : firstOf(packs, code, kind);
  const pack = packOf(packs, value);
  const busy = pack ? installLabel(queue, percent, pack.id) : "";
  const inUse = current === value && pack?.installed;

  const use = () => {
    if (pack && !pack.installed) install(pack.id);
    onUse(value);
  };

  const sizeFor = (k: Kind) => {
    if (k === "builtIn") return "None";
    const p = packOf(packs, firstOf(packs, code, k));
    return p ? sizeOf(p.size_kb) : "";
  };

  return (
    <Page
      title={languageName(code, "en")}
      sub="Choose what checks this language. You can change it any time."
      end={
        <Button size="sm" variant="secondary" onClick={onBack}>
          ‹ Languages
        </Button>
      }
    >
      <div role="radiogroup" className="grid grid-cols-3 gap-[12px] pt-[6px]">
        {(["builtIn", "tool", "list"] as Kind[]).map((k) => {
          const offered = kinds.includes(k);
          const rows: [string, string][] = [
            ["Spelling", offered ? "Yes" : "—"],
            ["Grammar", offered && k !== "list" ? "Yes" : "—"],
            ["Style", offered && k !== "list" ? "Yes" : "—"],
            ["Download", offered ? sizeFor(k) : "—"],
            ["Memory", offered ? MEMORY[k] : "—"],
          ];
          return (
            <button
              key={k}
              type="button"
              role="radio"
              aria-checked={kind === k}
              disabled={!offered}
              onClick={() => setKind(k)}
              className={`flex cursor-pointer flex-col gap-[8px] border bg-surface p-[14px] text-start disabled:cursor-default disabled:opacity-45 ${
                kind === k && offered
                  ? "border-text shadow-[inset_0_0_0_1px_var(--color-text)]"
                  : "border-line"
              }`}
            >
              <span className="flex items-center justify-between gap-[8px]">
                <b className="font-display text-[20px] font-medium">
                  {NAME[k]}
                </b>
                <span
                  aria-hidden="true"
                  className={`size-[9px] rotate-45 border-[1.5px] ${kind === k && offered ? "border-text bg-text" : "border-line-strong"}`}
                />
              </span>
              <span className="w-full">
                {rows.map(([name, said]) => (
                  <span
                    key={name}
                    className="flex justify-between gap-[8px] border-t border-line py-[6px] text-[13px]"
                  >
                    <span className="text-ink-2">{name}</span>
                    <b>{said}</b>
                  </span>
                ))}
              </span>
              {k === "tool" && offered && (
                <Tag className="border-primary bg-primary text-on-primary">
                  Recommended
                </Tag>
              )}
              {!offered && (
                <span className="text-xs text-ink-2">
                  {k === "builtIn" ? "English only" : "Not for this language"}
                </span>
              )}
            </button>
          );
        })}
      </div>
      {pack && errors[pack.id] && (
        <p className="pt-2 font-semibold">{errors[pack.id]}</p>
      )}
      <div className="flex justify-end gap-[10px] pt-[18px]">
        {onDrop && (
          <Button variant="secondary" onClick={onDrop}>
            Remove this language
          </Button>
        )}
        {pack?.installed && !pack.built_in && !inUse && (
          <Button variant="danger" onClick={() => remove(pack.id)}>
            Delete download
          </Button>
        )}
        <Button variant="primary" disabled={!!busy || inUse} onClick={use}>
          {busy ||
            (inUse ? "In use" : pack?.installed ? "Use" : "Download and use")}
        </Button>
      </div>
    </Page>
  );
};
