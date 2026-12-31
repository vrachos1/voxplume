import React from "react";

/* eslint-disable i18next/no-literal-string -- sample sentences, not interface words */
/** The small moving pictures of the three features. */
const Capsule = () => (
  <span className="vp-capsule" aria-hidden="true">
    <svg viewBox="0 0 100 20" fill="none">
      <path
        d="M3 10C10 10 11 15 18 10S27 3 33 10S42 20 48 10S56 1 62 10S71 19 77 10S85 6 91 10"
        stroke="currentColor"
        strokeWidth="1.6"
      />
      <path d="M91 10l4-4 4 4-4 4Z" fill="currentColor" />
    </svg>
  </span>
);

export const DictateDemo = () => (
  <div className="vp-demo">
    <Capsule />
    <p>
      <span className="vp-word">Read</span>{" "}
      <span className="vp-word">verse</span>{" "}
      <span className="vp-word">out loud</span>
      <i className="vp-caret" />
    </p>
  </div>
);

/** Each mistake turns into its correction where it stands. */
const Swap = ({ from, to }: { from: string; to: string }) => (
  <span className="vp-swap">
    <span className="vp-from">{from}</span>
    <span className="vp-to">{to}</span>
  </span>
);

export const CorrectDemo = () => (
  <div className="vp-demo">
    <p>
      <Swap from="Their" to="They're" /> going to love the new{" "}
      <Swap from="desing" to="design" />.
    </p>
  </div>
);

export const RewriteDemo = () => (
  <div className="vp-demo vp-rewrite">
    <p className="vp-before">
      <mark>hey can u send me the file asap thx</mark>
    </p>
    <p className="vp-after">Could you send me the file soon? Thank you.</p>
  </div>
);
