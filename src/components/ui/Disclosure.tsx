import React from "react";

/** Rarely needed settings, out of the way until asked for. */
export const Disclosure: React.FC<{
  title: string;
  children: React.ReactNode;
}> = ({ title, children }) => (
  <details className="group text-sm">
    <summary className="flex cursor-pointer select-none list-none items-center gap-2 border-b border-text py-1 font-semibold text-text [&::-webkit-details-marker]:hidden">
      <span
        aria-hidden="true"
        className="size-2 -rotate-45 border-b-[1.5px] border-e-[1.5px] border-current transition-transform duration-[120ms] group-open:rotate-45"
      />
      {title}
    </summary>
    <div className="mt-3 space-y-6">{children}</div>
  </details>
);
