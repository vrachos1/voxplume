/** Which checkers each language can have, and which one the user gave it. */
import { useCallback, useEffect, useState } from "react";
import { commands, type Pack } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { usePackStore } from "@/stores/packStore";

/** What the bundled LanguageTool reads. */
const LANGUAGE_TOOL = (
  "ar ast be br ca da de el en eo es fa fr ga gl it ja km nl pl pt ro ru " +
  "sk sl sv ta tl uk zh"
).split(" ");

export const VARIANTS: Record<string, [string, string][]> = {
  en: [
    ["en-US", "United States"],
    ["en-GB", "United Kingdom"],
    ["en-AU", "Australia"],
    ["en-CA", "Canada"],
  ],
  de: [
    ["de-DE", "Germany"],
    ["de-AT", "Austria"],
    ["de-CH", "Switzerland"],
  ],
  pt: [
    ["pt-PT", "Portugal"],
    ["pt-BR", "Brazil"],
  ],
};

export type Kind = "builtIn" | "tool" | "list";

export const kindOf = (value: string): Kind =>
  value.startsWith("harper")
    ? "builtIn"
    : value.startsWith("languagetool")
      ? "tool"
      : "list";

export const languageName = (code: string, ui: string) =>
  new Intl.DisplayNames([ui], { type: "language" }).of(code) ?? code;

/** Dictionaries of one language, the plain one first. */
const lists = (packs: Pack[], code: string) =>
  packs.filter(
    (p) => p.code === code && !p.built_in && p.supported && p.id !== "smart",
  );

/** The variants a kind offers for a language, as [value to save, name]. */
export const variantsOf = (
  packs: Pack[],
  code: string,
  kind: Kind,
): [string, string][] => {
  if (kind === "builtIn")
    return [
      ["harper-us", "United States"],
      ["harper-gb", "United Kingdom"],
    ];
  if (kind === "tool")
    return (VARIANTS[code] ?? []).map(([v, name]) => [
      `languagetool:${v}`,
      name,
    ]);
  return lists(packs, code).map((p) => [
    p.id,
    /\((.*)\)/.exec(p.language)?.[1] ?? p.language,
  ]);
};

/** The kinds a language can have, the best first. */
export const kindsOf = (packs: Pack[], code: string): Kind[] => {
  const kinds: Kind[] = [];
  if (code === "en") kinds.push("builtIn");
  const tool = packs.find((p) => p.id === "languagetool");
  if (tool?.supported && LANGUAGE_TOOL.includes(code)) kinds.push("tool");
  if (lists(packs, code).length) kinds.push("list");
  return kinds;
};

export const firstOf = (packs: Pack[], code: string, kind: Kind) =>
  variantsOf(packs, code, kind)[0]?.[0] ?? "languagetool";

/** The pack a saved choice needs. */
export const packOf = (packs: Pack[], value: string) =>
  packs.find((p) => p.id === value.split(":")[0]);

/** Every language with at least one checker. */
export const allLanguages = (packs: Pack[]) =>
  [...new Set([...packs.map((p) => p.code), ...LANGUAGE_TOOL])].filter(
    (code) => code && kindsOf(packs, code).length,
  );

export const sizeOf = (kb: number) =>
  kb >= 1_000_000
    ? `${(kb / 1_000_000).toFixed(1)} GB`
    : kb >= 1000
      ? `${(kb / 1000).toFixed(1)} MB`
      : `${kb} KB`;

export const usePacks = () => {
  const [packs, setPacks] = useState<Pack[]>([]);
  const changes = usePackStore((s) => s.changes);
  const load = useCallback(async () => {
    const list = await commands.listCheckingPacks();
    if (list.status === "ok") setPacks(list.data);
  }, []);
  useEffect(() => {
    load();
  }, [load, changes]);
  return { packs, load };
};

/** The saved choices; before any, English with the best that is here. */
export const useCheckers = (packs: Pack[]) => {
  const { getSetting, updateSetting } = useSettings();
  const saved = getSetting("checkers") ?? {};
  const tool = packs.find((p) => p.id === "languagetool")?.installed;
  const chosen: Record<string, string> = Object.keys(saved).length
    ? (saved as Record<string, string>)
    : { en: tool ? "languagetool:en-US" : "harper-us" };
  return {
    chosen,
    choose: (code: string, value: string) =>
      updateSetting("checkers", { ...chosen, [code]: value }),
    drop: (code: string) => {
      const { [code]: _, ...rest } = chosen;
      return updateSetting("checkers", rest);
    },
  };
};
