import React from "react";
import { Rating } from "./Rating";

/** The wait cutoffs, in seconds: five diamonds under 2s, four under 3.5s, ... */
export const SPEED_CUTOFFS = [2, 3.5, 7.5, 20];

/** The speed step a wait earns (0–4); 0 also for an unmeasured model. */
export const speedLevel = (waitSeconds: number | undefined): number =>
  waitSeconds == null
    ? 0
    : SPEED_CUTOFFS.filter((cutoff) => waitSeconds < cutoff).length;

interface SpeedBarsProps {
  /** Undefined for a model nobody has timed. */
  level: number | undefined;
  className?: string;
}

/** The model's speed, one diamond for the slowest step and five for the fastest. */
export const SpeedBars: React.FC<SpeedBarsProps> = ({ level, className }) => (
  <Rating value={level == null ? undefined : level + 1} className={className} />
);
