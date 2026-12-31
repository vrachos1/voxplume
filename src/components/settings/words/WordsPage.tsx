/* eslint-disable i18next/no-literal-string -- this page is not yet translated */
// The one word list dictation and every checker use: an overview, and a
// browser for when there are many.

import { useEffect, useState } from "react";
import { commands, type Word } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { useSettings } from "../../../hooks/useSettings";
import { Button } from "../../ui/Button";
import { Block, Page } from "../../ui/Page";
import { WordFinder } from "../WordFinder";
import { WordBrowser } from "./WordBrowser";
import { heardText, shelfOf, SHELVES, type Shelf } from "./words";

type View = { shelf: Shelf | "all"; adding: boolean } | null;

export const WordsPage = () => {
  const { getSetting, updateSetting, refreshSettings } = useSettings();
  const [view, setView] = useState<View>(null);
  const [finding, setFinding] = useState(false);
  const words = getSetting("words") ?? [];

  useEffect(() => {
    const find = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.code === "KeyF") {
        event.preventDefault();
        setView((now) => now ?? { shelf: "all", adding: false });
      }
    };
    window.addEventListener("keydown", find);
    return () => window.removeEventListener("keydown", find);
  }, []);

  const exportWords = async (chosen: Word[]) => {
    const result = await commands.exportWords(chosen);
    if (result.status === "error") notify({ title: result.error });
    else if (result.data) notify({ title: `${chosen.length} words saved` });
  };

  const importWords = async () => {
    const result = await commands.importWords();
    if (result.status === "error") return notify({ title: result.error });
    if (result.data === null) return;
    notify({ title: `${result.data} new words` });
    await refreshSettings();
  };

  if (view) {
    return (
      <WordBrowser
        words={words}
        shelf={view.shelf}
        adding={view.adding}
        onChange={(next) => updateSetting("words", next)}
        onExport={exportWords}
        onBack={() => setView(null)}
      />
    );
  }

  const shelves = (Object.keys(SHELVES) as Shelf[])
    .map((shelf) => ({
      shelf,
      count: words.filter((w) => shelfOf(w) === shelf).length,
    }))
    .filter((s) => s.shelf !== "other" || s.count > 0);
  const lately = words.slice(-4).reverse();
  const tool = (title: string, sub: string, buttons: React.ReactNode) => (
    <div className="flex items-center justify-between gap-3 border-b border-line py-[9px]">
      <span className="min-w-0">
        <b className="block">{title}</b>
        <span className="text-[12.5px] text-ink-2">{sub}</span>
      </span>
      <span className="flex shrink-0 gap-2">{buttons}</span>
    </div>
  );

  return (
    <Page
      title="My words"
      sub="Names and special words. Dictation writes them your way and no checker underlines them. You can also add one from any correction."
      end={
        <Button
          size="sm"
          onClick={() => setView({ shelf: "all", adding: true })}
        >
          + Add a word
        </Button>
      }
    >
      <div className="grid grid-cols-[repeat(auto-fit,minmax(230px,1fr))] gap-[12px]">
        {shelves.map(({ shelf, count }) => (
          <div key={shelf} className="border border-line bg-surface p-[14px]">
            <h3 className="m-0 flex items-baseline justify-between gap-2 font-display text-[17px]">
              {SHELVES[shelf]}
              <span className="font-mono text-[12px] text-ink-2">{count}</span>
            </h3>
            <div className="mt-[10px] flex justify-end">
              <Button
                size="sm"
                variant="secondary"
                onClick={() => setView({ shelf, adding: false })}
              >
                Browse
              </Button>
            </div>
          </div>
        ))}
      </div>
      <div className="mt-[14px] flex flex-wrap items-center gap-3">
        <Button onClick={() => setView({ shelf: "all", adding: false })}>
          Browse all {words.length} words
        </Button>
        <span className="text-[12.5px] text-ink-2">
          or press Ctrl + F to find one
        </span>
      </div>
      {lately.length > 0 && (
        <Block label="Added lately" className="mt-[18px]">
          {lately.map((w) => (
            <div
              key={w.word}
              className="flex justify-between gap-3 border-b border-line py-[9px]"
            >
              <b className="truncate">{w.word}</b>
              <span className="truncate text-ink-2">{heardText(w)}</span>
            </div>
          ))}
        </Block>
      )}
      <Block label="Tools" className="mt-[18px]">
        {tool(
          "Find words for me",
          "From your last dictation or the apps on this PC",
          <Button
            size="sm"
            variant="secondary"
            aria-expanded={finding}
            onClick={() => setFinding(!finding)}
          >
            {finding ? "Close" : "Look"}
          </Button>,
        )}
        {finding && <WordFinder />}
        {tool(
          "Move my words",
          "Between PCs, as one file",
          <>
            <Button size="sm" variant="secondary" onClick={importWords}>
              Import
            </Button>
            <Button
              size="sm"
              variant="secondary"
              disabled={!words.length}
              onClick={() => exportWords(words)}
            >
              Export
            </Button>
          </>,
        )}
      </Block>
    </Page>
  );
};
