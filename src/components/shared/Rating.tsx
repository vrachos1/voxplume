import React from "react";

/** A score out of five, drawn with the diamond of the VoxPlume logo. */
const DIAMOND = "M4.5 0.6 8.4 4.5 4.5 8.4 0.6 4.5Z";
const LEFT_HALF = "M4.5 0.6V8.4L0.6 4.5Z";

interface RatingProps {
  /** 0 to 5 in halves; undefined when nothing was measured. */
  value: number | undefined;
  /** Shown in place of the diamonds when there is no value. */
  empty?: string;
  label?: string;
  className?: string;
}

export const Rating: React.FC<RatingProps> = ({
  value,
  empty = "?",
  label,
  className = "",
}) =>
  value == null ? (
    <span className={`text-small leading-none text-ink-3 ${className}`}>
      {empty}
    </span>
  ) : (
    <span
      role="img"
      aria-label={label ?? `${value} / 5`}
      className={`inline-flex items-center gap-px text-text ${className}`}
    >
      {[1, 2, 3, 4, 5].map((i) => (
        <svg
          key={i}
          viewBox="0 0 9 9"
          className="size-[8px]"
          aria-hidden="true"
        >
          <path
            d={DIAMOND}
            fill={value >= i ? "currentColor" : "none"}
            stroke="currentColor"
            strokeWidth={1}
            opacity={value >= i - 0.5 ? 1 : 0.4}
          />
          {value === i - 0.5 && <path d={LEFT_HALF} fill="currentColor" />}
        </svg>
      ))}
    </span>
  );
