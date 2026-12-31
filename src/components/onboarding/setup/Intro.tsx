import React from "react";
import { Button } from "../../ui/Button";
import { Frame, type Feature } from "./Frame";
import { CorrectDemo, DictateDemo, RewriteDemo } from "./demos";
import { useSetupText } from "./text";

interface IntroProps {
  feature: Feature;
  onBack: () => void;
  onLater: () => void;
  onSetUp: () => void;
}

/** One feature, shown before anything is asked or downloaded. */
export const Intro: React.FC<IntroProps> = ({
  feature,
  onBack,
  onLater,
  onSetUp,
}) => {
  const words = useSetupText();
  const [at, title, body, action, demo] = {
    dictate: [
      0,
      words.dictateTitle,
      words.dictateBody,
      words.setUpDictation,
      <DictateDemo />,
    ],
    correct: [
      1,
      words.correctTitle,
      words.correctBody,
      words.setUpCorrection,
      <CorrectDemo />,
    ],
    rewrite: [
      2,
      words.rewriteTitle,
      words.rewriteBody,
      words.setUpRewriting,
      <RewriteDemo />,
    ],
  }[feature] as [number, string, string, string, React.ReactNode];
  return (
    <Frame
      at={at}
      onBack={onBack}
      onLater={onLater}
      primary={
        <Button variant="primary" size="lg" onClick={onSetUp}>
          {action}
        </Button>
      }
    >
      <div className="grid min-h-0 flex-1 grid-cols-[200px_1fr] gap-[32px]">
        <div className="self-center">
          <h1 className="m-0 font-display text-[28px] font-[650] leading-[1.15] tracking-[-0.015em]">
            {title}
          </h1>
          <p className="m-0 mt-[14px] text-ink-2">{body}</p>
        </div>
        <div className="cut-corner border-s border-text bg-surface px-[24px] text-[20px]">
          {demo}
        </div>
      </div>
    </Frame>
  );
};
