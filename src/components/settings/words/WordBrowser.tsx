/* eslint-disable i18next/no-literal-string -- this page is not yet translated */
// Every saved word, a page at a time, with one of them open beside the list.

import { useState } from "react";
import type { Word } from "@/bindings";
import { Button } from "../../ui/Button";
import { Dropdown } from "../../ui/Dropdown";
import { Input } from "../../ui/Input";
import { Page } from "../../ui/Page";
import { WordEditor } from "./WordEditor";
import { heardText, shelfOf, type Shelf } from "./words";

const PER_PAGE = 12;
const PILLS: [Shelf | "all", string][] = [
  ["all", "All"],
  ["names", "Names"],
  ["apps", "Apps"],
  ["replace", "Replacements"],
  ["learned", "Learned"],
  ["other", "Other"],
];
const NEW: Word = { word: "", heard_as: [] };

const pill = (on: boolean) =>
  `cursor-pointer rounded-full border px-[11px] py-[3px] text-[12.5px] font-semibold ${
    on ? "border-text bg-text text-surface" : "border-line-strong"
  }`;

export const WordBrowser: React.FC<{
  words: Word[];
  shelf: Shelf | "all";
  adding: boolean;
  onChange: (words: Word[]) => void;
  onExport: (words: Word[]) => void;
  onBack: () => void;
}> = ({ words, shelf, adding, onChange, onExport, onBack }) => {
  const [filter, setFilter] = useState(shelf);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("new");
  const [letter, setLetter] = useState("");
  const [page, setPage] = useState(0);
  const [ticked, setTicked] = useState<string[]>([]);
  const [sure, setSure] = useState(false);
  // The word open beside the list: its spelling, or "" for a new one.
  const [openWord, setOpenWord] = useState<string | null>(adding ? "" : null);

  const wanted = query.trim().toLowerCase();
  const shelved = words.filter(
    (w) =>
      (filter === "all" || shelfOf(w) === filter) &&
      `${w.word} ${heardText(w)}`.toLowerCase().includes(wanted),
  );
  const letters = [
    ...new Set(shelved.map((w) => w.word.charAt(0).toUpperCase())),
  ].sort((a, b) => a.localeCompare(b));
  const found = shelved.filter(
    (w) => !letter || w.word.charAt(0).toUpperCase() === letter,
  );
  if (sort === "az") found.sort((a, b) => a.word.localeCompare(b.word));
  else found.reverse();

  const pages = Math.max(1, Math.ceil(found.length / PER_PAGE));
  const at = Math.min(page, pages - 1);
  const shown = found.slice(at * PER_PAGE, (at + 1) * PER_PAGE);
  const picked = words.filter((w) => ticked.includes(w.word));
  const open = openWord === "" ? NEW : words.find((w) => w.word === openWord);

  const narrow = (change: () => void) => {
    change();
    setPage(0);
    setSure(false);
  };
  const tick = (names: string[], on: boolean) => {
    setSure(false);
    setTicked(
      on
        ? [...new Set([...ticked, ...names])]
        : ticked.filter((name) => !names.includes(name)),
    );
  };
  const save = (word: Word) => {
    onChange(
      openWord
        ? words.map((w) => (w.word === openWord ? word : w))
        : [...words, word],
    );
    setOpenWord(word.word);
  };
  const remove = (names: string[]) => {
    onChange(words.filter((w) => !names.includes(w.word)));
    setTicked(ticked.filter((name) => !names.includes(name)));
    setSure(false);
    if (openWord && names.includes(openWord)) setOpenWord(null);
  };

  return (
    <Page
      title="All words"
      end={
        <>
          <Button size="sm" variant="secondary" onClick={onBack}>
            ‹ Back
          </Button>
          <Button size="sm" onClick={() => setOpenWord("")}>
            + Add a word
          </Button>
        </>
      }
    >
      <div className="flex flex-wrap items-center gap-2">
        <Input
          type="search"
          autoFocus
          className="min-w-[220px] flex-1"
          aria-label="Search your words"
          placeholder={`Search ${words.length} words`}
          value={query}
          onChange={(e) =>
            narrow(() => {
              setQuery(e.target.value);
              setLetter("");
            })
          }
        />
        <Dropdown
          tone="neutral"
          options={[
            { value: "new", label: "Newest first" },
            { value: "az", label: "A to Z" },
          ]}
          selectedValue={sort}
          onSelect={(value) => narrow(() => setSort(value))}
        />
      </div>
      <div className="mt-[10px] flex flex-wrap gap-[6px]">
        {PILLS.map(([value, label]) => (
          <button
            key={value}
            type="button"
            aria-pressed={filter === value}
            className={pill(filter === value)}
            onClick={() =>
              narrow(() => {
                setFilter(value);
                setLetter("");
              })
            }
          >
            {label}
          </button>
        ))}
      </div>
      {letters.length > 1 && (
        <div className="mt-[8px] flex flex-wrap gap-[2px] font-mono text-[12px]">
          {["", ...letters].map((l) => (
            <button
              key={l}
              type="button"
              aria-pressed={letter === l}
              className={`min-w-[22px] cursor-pointer px-[4px] ${
                letter === l ? "bg-text text-surface" : "text-ink-2"
              }`}
              onClick={() => narrow(() => setLetter(l))}
            >
              {l || "All"}
            </button>
          ))}
        </div>
      )}
      <div className="mt-[10px] flex flex-wrap items-start gap-[16px]">
        <div className="min-w-[300px] flex-[1.5]">
          <div className="mb-[6px] flex flex-wrap items-center gap-2">
            {picked.length > 0 && (
              <>
                <Button
                  size="sm"
                  variant="danger"
                  onClick={() =>
                    sure ? remove(picked.map((w) => w.word)) : setSure(true)
                  }
                >
                  {sure
                    ? `Press again to delete ${picked.length}`
                    : `Delete ${picked.length}`}
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => onExport(picked)}
                >
                  Export {picked.length}
                </Button>
              </>
            )}
            <span className="flex-1" />
            {pages > 1 && (
              <span className="flex items-center gap-2 text-ink-2">
                <Button
                  size="sm"
                  variant="secondary"
                  aria-label="Previous page"
                  disabled={at === 0}
                  onClick={() => setPage(at - 1)}
                >
                  ‹
                </Button>
                Page {at + 1} of {pages}
                <Button
                  size="sm"
                  variant="secondary"
                  aria-label="Next page"
                  disabled={at === pages - 1}
                  onClick={() => setPage(at + 1)}
                >
                  ›
                </Button>
              </span>
            )}
          </div>
          <table className="w-full table-fixed border-collapse text-start">
            <thead>
              <tr className="border-b border-line-strong font-mono text-[11px] uppercase text-ink-2">
                <th className="w-[30px] py-[6px] text-start">
                  <input
                    type="checkbox"
                    className="accent-[var(--color-text)]"
                    aria-label="Tick every word on this page"
                    checked={
                      shown.length > 0 &&
                      shown.every((w) => ticked.includes(w.word))
                    }
                    onChange={(e) =>
                      tick(
                        shown.map((w) => w.word),
                        e.target.checked,
                      )
                    }
                  />
                </th>
                <th className="w-[40%] text-start font-normal">Word</th>
                <th className="text-start font-normal">Heard as</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((w) => (
                <tr
                  key={w.word}
                  className={`h-[36px] border-b border-line ${
                    openWord === w.word ? "bg-surface" : ""
                  }`}
                >
                  <td>
                    <input
                      type="checkbox"
                      className="accent-[var(--color-text)]"
                      aria-label={`Tick ${w.word}`}
                      checked={ticked.includes(w.word)}
                      onChange={(e) => tick([w.word], e.target.checked)}
                    />
                  </td>
                  <td>
                    <button
                      type="button"
                      className="max-w-full cursor-pointer truncate text-start font-bold"
                      onClick={() => setOpenWord(w.word)}
                    >
                      {w.word}
                    </button>
                  </td>
                  <td className="truncate text-ink-2">{heardText(w)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {!shown.length && (
            <p className="m-0 py-3 text-ink-2">
              {words.length ? "No word matches." : "No words yet."}
            </p>
          )}
        </div>
        {open && (
          <div className="min-w-[240px] flex-1">
            <WordEditor
              key={openWord ?? ""}
              word={open}
              onSave={save}
              onDelete={openWord ? () => remove([openWord]) : undefined}
            />
          </div>
        )}
      </div>
    </Page>
  );
};
