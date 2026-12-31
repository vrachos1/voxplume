// Every pack download goes through here, one at a time: they share one
// percentage, and the same pack must never be fetched twice at once. It also
// keeps the state when the page that started the download is closed.

import { create } from "zustand";
import { commands } from "@/bindings";

interface PackState {
  /** Ids waiting or installing; the first one is the one in progress. */
  queue: string[];
  /** Of the pack in progress; 0 when not known. */
  percent: number;
  errors: Record<string, string>;
  /** Goes up after each download or removal, so lists reload. */
  changes: number;
  install: (id: string) => void;
  remove: (id: string) => Promise<void>;
}

let running = false;

export const usePackStore = create<PackState>()((set, get) => {
  const fail = (id: string, error: string) =>
    set({ errors: { ...get().errors, [id]: error } });

  const run = async () => {
    if (running) return;
    running = true;
    while (get().queue.length) {
      const id = get().queue[0];
      // Only the big packs report a percentage.
      const counted = id === "smart" || id === "languagetool";
      // Asked only after a moment, so the last pack's figure is not shown.
      const timer = counted
        ? setInterval(
            async () => set({ percent: await commands.checkingProgress() }),
            1000,
          )
        : undefined;
      try {
        const done = await commands.downloadCheckingPack(id);
        if (done.status === "error") fail(id, done.error);
      } catch (error) {
        fail(id, String(error));
      }
      clearInterval(timer);
      set({
        queue: get().queue.slice(1),
        percent: 0,
        changes: get().changes + 1,
      });
    }
    running = false;
  };

  return {
    queue: [],
    percent: 0,
    errors: {},
    changes: 0,
    install: (id) => {
      if (get().queue.includes(id)) return;
      const { [id]: _, ...errors } = get().errors;
      set({ queue: [...get().queue, id], errors });
      run();
    },
    remove: async (id) => {
      const done = await commands.deleteCheckingPack(id);
      if (done.status === "error") fail(id, done.error);
      set({ changes: get().changes + 1 });
    },
  };
});

/** What a pack's button says while it is queued or installing. */
export const installLabel = (queue: string[], percent: number, id: string) =>
  queue[0] === id
    ? `Installing…${percent ? ` ${percent}%` : ""}`
    : queue.includes(id)
      ? "Waiting…"
      : "";
