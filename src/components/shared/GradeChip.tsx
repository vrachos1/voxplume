import React from "react";
import { Rating } from "./Rating";

export type GradeLetter = "A" | "B" | "C" | "D" | "F" | "none";

const STARS: Record<Exclude<GradeLetter, "none">, number> = {
  A: 5,
  B: 4,
  C: 3,
  D: 2,
  F: 1,
};

/** A letter grade as diamonds; a minus grade loses half of one. */
export const ratingOf = (
  letter: GradeLetter,
  label: string,
): number | undefined => {
  if (letter === "none") return undefined;
  const minus = /[-−]$/.test(label) && letter !== "F";
  return STARS[letter] - (minus ? 0.5 : 0);
};

interface GradeChipProps {
  letter: GradeLetter;
  /** The grade's own text, or "—" / "?" when there is none. */
  label: string;
}

/** A model's accuracy for one language. */
export const GradeChip: React.FC<GradeChipProps> = ({ letter, label }) => (
  <Rating value={ratingOf(letter, label)} empty={label} />
);
