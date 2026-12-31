import type { Kind } from "@/lib/checkers";

const NAMES = ["Spelling", "Grammar", "Style"];

/** What a kind of checker catches: a word list only reads spelling. */
export const Catches = ({ kind }: { kind: Kind }) => (
  <span className="flex gap-[5px]">
    {NAMES.map((name, i) => {
      const on = kind !== "list" || i === 0;
      return (
        <span
          key={name}
          aria-label={on ? name : `No ${name.toLowerCase()}`}
          className={`rounded-chip border px-[7px] py-[1px] font-mono text-[11px] ${
            on
              ? "border-text text-text"
              : "border-dashed border-line text-ink-3 line-through"
          }`}
        >
          {name}
        </span>
      );
    })}
  </span>
);
