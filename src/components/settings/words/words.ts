import type { Word } from "@/bindings";

export type Shelf = "names" | "apps" | "replace" | "learned" | "other";

export const SHELVES: Record<Shelf, string> = {
  names: "Names and places",
  apps: "Apps and tools",
  replace: "Say this, write that",
  learned: "Learned from my fixes",
  other: "Other words",
};

/** Each word sits on one shelf, so the counts add up. */
export const shelfOf = (word: Word): Shelf => {
  if (word.learned) return "learned";
  if (word.group === "name") return "names";
  if (word.group === "app") return "apps";
  return word.heard_as?.length ? "replace" : "other";
};

export const clean = (text: string) =>
  text.replace(/[<>"]/g, "").replace(/\s+/g, " ").trim().slice(0, 50);

export const heardText = (word: Word) => (word.heard_as ?? []).join(", ");
