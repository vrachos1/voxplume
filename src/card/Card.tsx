/* eslint-disable i18next/no-literal-string -- the card is not yet translated */
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands } from "@/bindings";
import type { CardChoice, CardData, Kind } from "@/bindings";

/** Reasons and suggestions longer than this are cut until asked for. */
const SHORT_REASON = 60;
const SHORT_FIX = 60;

const NAMES: Record<Kind, string> = {
  spelling: "Spelling",
  grammar: "Grammar",
  style: "Style",
  other: "Suggestion",
};

const shown = (text: string) => (text === "" ? "Remove it" : text);

export const Card = () => {
  const [data, setData] = useState<CardData | null>(null);
  const [whole, setWhole] = useState(false);
  const [more, setMore] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const load = async () => {
      setWhole(false);
      setMore(false);
      setData(await commands.cardData());
    };
    const stop = listen("card-open", load);
    load();
    return () => {
      stop.then((off) => off());
    };
  }, []);

  // The window is made as tall as what is drawn in it.
  useLayoutEffect(() => {
    if (data && box.current) {
      commands.cardSize(box.current.offsetHeight);
    }
  }, [data, whole, more]);

  if (!data) return null;
  const choose = (choice: CardChoice) => commands.cardChoice(choice);
  const [first, ...others] = data.suggestions;
  const longReason = data.message.length > SHORT_REASON;
  const longFix = (first?.length ?? 0) > SHORT_FIX;
  const cut = longReason || longFix;

  return (
    <div ref={box} className="card-space">
      <div className="card" data-kind={data.kind}>
        <header>
          <span className="card-kind">{NAMES[data.kind]}</span>
          <button aria-label="Close" onClick={() => choose("close")}>
            ×
          </button>
        </header>
        {first !== undefined && (
          <button className="card-fix" onClick={() => choose({ fix: 0 })}>
            <span className={longFix && !whole ? "card-cut" : undefined}>
              {shown(first)}
            </span>
          </button>
        )}
        {others.length > 0 && (
          <div className="card-others">
            {others.slice(0, 4).map((other, i) => (
              <button key={other} onClick={() => choose({ fix: i + 1 })}>
                {shown(other)}
              </button>
            ))}
          </div>
        )}
        {(data.message || cut) && (
          <p className="card-why">
            {!longReason || whole ? data.message.replace(/`/g, "'") : ""}
            {cut && (
              <button onClick={() => setWhole(!whole)}>
                {whole ? "Less" : longFix ? "Show all" : "Why?"}
              </button>
            )}
          </p>
        )}
        <footer>
          {data.addable && (
            <button onClick={() => choose("add")}>Add to my words</button>
          )}
          <button onClick={() => choose("ignore")}>Ignore</button>
          <button
            className="card-dots"
            aria-label="More"
            aria-expanded={more}
            onClick={() => setMore(!more)}
          >
            ···
          </button>
        </footer>
        {more && (
          <div className="card-menu">
            {data.has_rule && (
              <button onClick={() => choose("ignore_rule")}>
                Ignore this rule everywhere
              </button>
            )}
            <button onClick={() => choose("quiet_app")}>
              No underlines in this app
            </button>
            <button onClick={() => choose("rewrite")}>
              Rewrite the whole paragraph
            </button>
            <button onClick={() => choose("settings")}>Correct settings</button>
          </div>
        )}
      </div>
    </div>
  );
};
