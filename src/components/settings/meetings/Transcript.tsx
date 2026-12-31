// Hours of talk, read ten minutes at a time: stretches fold, a search finds
// every place and steps through them, and a time starts the sound there.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Line } from "@/bindings";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { CHAPTER, clock } from "./format";

const WHO = ["Everyone", "You", "Others"] as const;

const marked = (text: string, wanted: string) => {
  if (!wanted) return text;
  const lower = text.toLowerCase();
  const parts = [];
  let from = 0;
  for (
    let at = lower.indexOf(wanted);
    at >= 0;
    at = lower.indexOf(wanted, from)
  ) {
    parts.push(text.slice(from, at));
    parts.push(<mark key={at}>{text.slice(at, at + wanted.length)}</mark>);
    from = at + wanted.length;
  }
  parts.push(text.slice(from));
  return parts;
};

export const Transcript = ({
  lines,
  onPlay,
}: {
  lines: Line[];
  onPlay: (at: number) => void;
}) => {
  const [query, setQuery] = useState("");
  const [who, setWho] = useState<(typeof WHO)[number]>("Everyone");
  const [hit, setHit] = useState(0);
  const [open, setOpen] = useState<number | null>(
    lines.length ? Math.floor(lines[0].at / CHAPTER) : null,
  );
  const current = useRef<HTMLDivElement>(null);
  const wanted = query.trim().toLowerCase();

  const shown = useMemo(
    () => lines.filter((l) => who === "Everyone" || l.you === (who === "You")),
    [lines, who],
  );
  const hits = useMemo(
    () =>
      wanted ? shown.filter((l) => l.text.toLowerCase().includes(wanted)) : [],
    [shown, wanted],
  );
  const found = hits[Math.min(hit, hits.length - 1)];
  const chapters = useMemo(() => {
    const byChapter = new Map<number, Line[]>();
    shown.forEach((l) => {
      const n = Math.floor(l.at / CHAPTER);
      byChapter.set(n, [...(byChapter.get(n) ?? []), l]);
    });
    return [...byChapter];
  }, [shown]);

  useEffect(() => {
    if (found) setOpen(Math.floor(found.at / CHAPTER));
  }, [found]);
  useEffect(() => {
    current.current?.scrollIntoView({ block: "center" });
  }, [found, open]);

  const step = (by: number) =>
    setHit(
      (h) => (Math.min(h, hits.length - 1) + by + hits.length) % hits.length,
    );

  return (
    <div>
      <div className="flex flex-wrap items-center gap-2">
        <Input
          type="search"
          className="min-w-[200px] flex-1"
          aria-label="Search this meeting"
          placeholder="Search this meeting"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setHit(0);
          }}
          onKeyDown={(e) => e.key === "Enter" && hits.length && step(1)}
        />
        {wanted && (
          <>
            <span className="text-[12.5px] text-ink-2">
              {hits.length
                ? `${Math.min(hit, hits.length - 1) + 1} of ${hits.length}`
                : "none"}
            </span>
            <Button
              size="sm"
              variant="secondary"
              aria-label="Previous"
              disabled={!hits.length}
              onClick={() => step(-1)}
            >
              ‹
            </Button>
            <Button
              size="sm"
              variant="secondary"
              aria-label="Next"
              disabled={!hits.length}
              onClick={() => step(1)}
            >
              ›
            </Button>
          </>
        )}
      </div>
      <div className="my-[10px] flex gap-2">
        {WHO.map((name) => (
          <button
            key={name}
            type="button"
            aria-pressed={who === name}
            onClick={() => setWho(name)}
            className={`cursor-pointer rounded-full border px-[12px] py-[4px] text-[12.5px] font-semibold ${
              who === name
                ? "border-text bg-text text-surface"
                : "border-line-strong"
            }`}
          >
            {name}
          </button>
        ))}
      </div>
      {chapters.map(([n, said]) => (
        <section key={n}>
          <button
            type="button"
            aria-expanded={open === n}
            onClick={() => setOpen(open === n ? null : n)}
            className="flex w-full cursor-pointer justify-between gap-3 border-b border-line-strong py-[7px] text-start"
          >
            <span className="min-w-0 truncate">
              {open === n ? "⌄" : "›"} {said[0].text}
            </span>
            <span className="shrink-0 font-mono text-[11px] text-ink-2">
              {clock(n * CHAPTER)}
            </span>
          </button>
          {open === n &&
            said.map((l) => (
              <div
                key={`${l.at}-${l.you}`}
                ref={l === found ? current : undefined}
                className={`py-[6px] ${l === found ? "bg-surface" : ""}`}
              >
                <button
                  type="button"
                  onClick={() => onPlay(l.at)}
                  className="cursor-pointer font-mono text-[11px] text-ink-2 hover:underline"
                >
                  ▶ {clock(l.at)} · {l.you ? "You" : "Others"}
                </button>
                <p className="m-0 select-text">{marked(l.text, wanted)}</p>
              </div>
            ))}
        </section>
      ))}
    </div>
  );
};
