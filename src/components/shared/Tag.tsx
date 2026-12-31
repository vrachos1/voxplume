import React from "react";

/** A small rounded word beside a name ("Recommended", "Old format"). */
export const Tag: React.FC<React.HTMLAttributes<HTMLSpanElement>> = ({
  className = "",
  ...props
}) => (
  <span
    className={`shrink-0 whitespace-nowrap rounded-control border px-[6px] font-mono text-[10.5px] leading-[17px] ${className.includes("bg-") ? "" : "border-line-strong text-ink-2"} ${className}`}
    {...props}
  />
);
