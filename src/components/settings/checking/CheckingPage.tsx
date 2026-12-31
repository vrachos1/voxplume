/* eslint-disable i18next/no-literal-string -- names of checkers and pages not yet translated */
// The user's languages, each with its checker; the other screens open from here.

import { useState } from "react";
import type { Pack } from "@/bindings";
import {
  firstOf,
  kindOf,
  kindsOf,
  languageName,
  packOf,
  sizeOf,
  useCheckers,
  usePacks,
  variantsOf,
  type Kind,
} from "@/lib/checkers";
import { installLabel, usePackStore } from "../../../stores/packStore";
import { Catches } from "../../shared/Catches";
import { Button } from "../../ui/Button";
import { Dropdown } from "../../ui/Dropdown";
import { TextModelCard } from "../writing/TextModelCard";
import { WritingModels } from "../writing/WritingModels";
import { InfoTooltip } from "../../ui/InfoTooltip";
import { Block, Page } from "../../ui/Page";
import { AddLanguage } from "./AddLanguage";
import { CheckerView } from "./CheckerView";
import { LiveCheck } from "./LiveCheck";
import { TryChecker } from "./TryChecker";
import { LineColours, TurnedOff } from "./TurnedOff";

const KIND_NAME: Record<Kind, string> = {
  builtIn: "Built-in",
  tool: "LanguageTool",
  list: "Word list",
};

type View =
  | { at: "main" }
  | { at: "models" }
  | { at: "add" }
  | { at: "language"; code: string };

export const CheckingPage = () => {
  const { packs } = usePacks();
  const { chosen, choose, drop } = useCheckers(packs);
  const { queue, percent, errors, install } = usePackStore();
  const [view, setView] = useState<View>({ at: "main" });
  const [trying, setTrying] = useState(false);
  const main = () => setView({ at: "main" });
  const mine = Object.keys(chosen).sort(
    (a, b) => Number(b === "en") - Number(a === "en") || a.localeCompare(b),
  );

  if (view.at === "add")
    return (
      <AddLanguage
        packs={packs}
        mine={mine}
        onBack={main}
        onChoose={(code) => setView({ at: "language", code })}
      />
    );
  if (view.at === "language") {
    const { code } = view;
    return (
      <CheckerView
        code={code}
        packs={packs}
        current={chosen[code]}
        onBack={main}
        onUse={(value) => {
          choose(code, value);
          main();
        }}
        onDrop={
          chosen[code] && mine.length > 1
            ? () => {
                drop(code);
                main();
              }
            : undefined
        }
      />
    );
  }

  const row = (code: string) => {
    const value = chosen[code];
    const kind = kindOf(value);
    const pack: Pack | undefined = packOf(packs, value);
    const busy = pack ? installLabel(queue, percent, pack.id) : "";
    const variants = variantsOf(packs, code, kind);
    return (
      <li
        key={code}
        className="flex items-center gap-[10px] border-b border-line py-[10px]"
      >
        <span className="w-[130px]">
          <b className="block">{languageName(code, "en")}</b>
          {pack && !pack.installed ? (
            <span className="block text-xs text-ink-2">
              {`${sizeOf(pack.size_kb)} to download`}
            </span>
          ) : variants.length > 1 ? (
            <select
              aria-label={`${languageName(code, "en")} variant`}
              className="-ms-[3px] max-w-full cursor-pointer bg-transparent text-xs text-ink-2"
              value={value}
              onChange={(event) => choose(code, event.target.value)}
            >
              {variants.map(([v, name]) => (
                <option key={v} value={v}>
                  {name}
                </option>
              ))}
            </select>
          ) : (
            <span className="block text-xs text-ink-2">Ready</span>
          )}
          {pack && errors[pack.id] && (
            <span className="block text-xs font-semibold">
              {errors[pack.id]}
            </span>
          )}
        </span>
        <Dropdown
          tone="neutral"
          selectedValue={kind}
          onSelect={(k) => choose(code, firstOf(packs, code, k as Kind))}
          options={kindsOf(packs, code).map((k) => ({
            value: k,
            label: KIND_NAME[k],
          }))}
        />
        <span className="flex flex-1 justify-end">
          <Catches kind={kind} />
        </span>
        {pack && !pack.installed && (
          <Button
            size="sm"
            variant="primary"
            disabled={!!busy}
            onClick={() => install(pack.id)}
          >
            {busy || "Download"}
          </Button>
        )}
        <Button
          size="sm"
          variant="secondary"
          aria-label={`Compare checkers for ${languageName(code, "en")}`}
          onClick={() => setView({ at: "language", code })}
        >
          ⋯
        </Button>
      </li>
    );
  };

  if (view.at === "models") return <WritingModels onBack={main} />;

  return (
    <Page
      title="Correct"
      sub="Click a marked word in any app to fix or ignore it. Nothing leaves your computer."
    >
      <LiveCheck />
      <LineColours />
      <Block
        label="Your languages"
        info="Each text is read by the checker of the language it is written in. Password boxes and terminals are never read. Words in My words are never marked."
      >
        <ul className="m-0 list-none p-0">
          {packs.length > 0 && mine.map(row)}
        </ul>
      </Block>
      <div className="pt-[12px]">
        <Button variant="secondary" onClick={() => setView({ at: "add" })}>
          + Add a language
        </Button>
      </div>
      <Block label="Extra" className="mt-[16px]">
        <div className="flex items-center justify-between gap-3 py-[10px]">
          <b className="flex items-center gap-[6px]">
            Try it on a text
            <InfoTooltip text="Paste or type text and check it here. Nothing leaves your computer." />
          </b>
          <Button
            size="sm"
            variant="secondary"
            onClick={() => setTrying((t) => !t)}
          >
            {trying ? "Close" : "Open"}
          </Button>
        </div>
        {trying && <TryChecker packs={packs} />}
        <LiveCheck deep />
        <TextModelCard onBrowse={() => setView({ at: "models" })} />
      </Block>
      <TurnedOff />
    </Page>
  );
};
