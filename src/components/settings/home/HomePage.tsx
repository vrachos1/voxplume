// The first page: what VoxPlume can do right now, the last thing you said, and
// what is installed on this computer.

import { useEffect, useState } from "react";
import { commands, events, type HistoryEntry, type Pack } from "@/bindings";
import type { SidebarSection } from "../../Sidebar";
import { useModelStore } from "../../../stores/modelStore";
import { useSettings } from "../../../hooks/useSettings";
import { usePackStore } from "../../../stores/packStore";
import { copyToClipboard } from "../history/clipboard";
import { Button } from "../../ui/Button";
import { Block, Keys, Page, keyText } from "../../ui/Page";

const TEXT = {
  title: "Home",
  sub: "Works in Windows text boxes. Everything runs on this computer.",
  local: "Everything runs on this PC",
  ready: "Ready",
  needsModel: "Needs a model",
  installing: "Installing",
  off: "Switched off",
  setUp: "Set up",
  open: "Open",
  dictate: "Dictate",
  dictateHow: "Speak and it is typed where your cursor is.",
  correct: "Correct",
  correctHow: "Coloured lines under mistakes, in any app.",
  correctKey: "Click the word",
  rewrite: "Rewrite",
  rewriteHow: "Select text and change its tone.",
  last: "Last dictation",
  nothingYet: "Nothing dictated yet.",
  copy: "Copy",
  copied: "Copied",
  teach: "Teach a word",
  week: "This week",
  spoken: (words: number) => `${words.toLocaleString()} words spoken`,
  word: "Fix one word",
  wordHow: "With your cursor on a word",
};

export const HomePage = ({
  onOpen,
}: {
  onOpen: (section: SidebarSection) => void;
}) => {
  const { getSetting } = useSettings();
  const model = useModelStore((state) =>
    state.models.find((m) => m.id === state.currentModel),
  );
  const [packs, setPacks] = useState<Pack[] | null>(null);
  const [last, setLast] = useState<HistoryEntry | null>(null);
  const [copied, setCopied] = useState(false);
  const { queue, changes } = usePackStore();

  const [week, setWeek] = useState(0);
  const counting = getSetting("count_words") ?? false;
  useEffect(() => {
    if (counting) commands.wordsThisWeek().then(setWeek);
  }, [counting]);

  useEffect(() => {
    commands.listCheckingPacks().then((list) => {
      if (list.status === "ok") setPacks(list.data);
    });
  }, [changes]);

  useEffect(() => {
    const load = () =>
      commands.getHistoryEntries(null, 1).then((page) => {
        if (page.status === "ok") setLast(page.data.entries[0] ?? null);
      });
    load();
    const unlisten = events.historyUpdatePayload.listen(() => load());
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const bindings = getSetting("bindings");
  const shortcut = (id: string) => keyText(bindings?.[id]?.current_binding);
  const smart = packs?.some((p) => p.id === "smart" && p.installed) ?? false;
  const underlines = getSetting("live_check") ?? true;
  const lastText = last?.transcription_text.trim() ?? "";

  const cards: {
    title: string;
    how: string;
    keys: string;
    ready: boolean;
    state: string;
    page: SidebarSection;
  }[] = [
    {
      title: TEXT.dictate,
      how: TEXT.dictateHow,
      keys: shortcut("transcribe"),
      ready: !!model,
      state: model ? TEXT.ready : TEXT.needsModel,
      page: "general",
    },
    {
      title: TEXT.correct,
      how: TEXT.correctHow,
      keys: TEXT.correctKey,
      ready: underlines,
      state: underlines ? TEXT.ready : TEXT.off,
      page: "checking",
    },
    {
      title: TEXT.rewrite,
      how: TEXT.rewriteHow,
      keys: shortcut("rewrite_selection"),
      ready: smart,
      state: smart
        ? TEXT.ready
        : queue.includes("smart")
          ? TEXT.installing
          : TEXT.needsModel,
      page: "writing",
    },
  ];

  const copy = async () => {
    if (await copyToClipboard(lastText)) {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    }
  };

  return (
    <Page title={TEXT.title} sub={TEXT.sub} end={TEXT.local}>
      <div className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-[12px]">
        {cards.map((card) => (
          <div
            key={card.title}
            className="flex flex-col items-start gap-[10px] border border-line-strong bg-surface p-[14px]"
          >
            <h3 className="m-0 flex w-full items-center justify-between font-display text-[20px]">
              {card.title}
              <i
                aria-hidden="true"
                className={`size-[9px] rotate-45 border-[1.5px] ${
                  card.ready ? "border-text bg-text" : "border-line-strong"
                }`}
              />
            </h3>
            <p className="m-0 min-h-[40px] text-[13px] text-ink-2">
              {card.how}
            </p>
            <Keys>{card.keys}</Keys>
            <div className="flex w-full items-center justify-between gap-2">
              <span className="text-[12.5px] text-ink-2">{card.state}</span>
              <Button
                size="sm"
                variant={card.ready ? "secondary" : "primary"}
                onClick={() => onOpen(card.page)}
              >
                {card.ready ? TEXT.open : TEXT.setUp}
              </Button>
            </div>
          </div>
        ))}
      </div>
      <Block label={TEXT.last} className="mt-[18px]">
        <div className="mt-2 border border-line-strong bg-surface p-4">
          {lastText ? (
            <p
              dir="auto"
              className="m-0 line-clamp-3 select-text font-display text-[18px] leading-7"
            >
              {lastText}
            </p>
          ) : (
            <p className="m-0 text-ink-2">{TEXT.nothingYet}</p>
          )}
          <div className="mt-3 flex flex-wrap justify-end gap-2">
            <Button
              size="sm"
              variant="secondary"
              disabled={!lastText}
              onClick={copy}
            >
              {copied ? TEXT.copied : TEXT.copy}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              onClick={() => onOpen("words")}
            >
              {TEXT.teach}
            </Button>
          </div>
        </div>
      </Block>
      {counting && (
        <div className="mt-[18px] flex justify-between gap-3 border-b border-line py-[10px]">
          <span className="font-semibold">{TEXT.week}</span>
          <span className="text-ink-2">{TEXT.spoken(week)}</span>
        </div>
      )}
      <div className="mt-[14px] flex flex-wrap items-center justify-between gap-3 border-b border-line py-[10px]">
        <span>
          <b className="block">{TEXT.word}</b>
          <span className="text-[12.5px] text-ink-2">{TEXT.wordHow}</span>
        </span>
        <Keys>{shortcut("suggest_word")}</Keys>
      </div>
    </Page>
  );
};
