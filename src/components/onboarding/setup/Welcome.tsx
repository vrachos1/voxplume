import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../ui/Button";
import { AppLanguageMenu } from "../AppLanguageMenu";
import { useSettings } from "@/hooks/useSettings";
import { getSupportedLanguage } from "@/i18n";
import { useOnboardingStore } from "../onboardingStore";
import { Frame, Title } from "./Frame";
import { CorrectDemo, DictateDemo, RewriteDemo } from "./demos";
import { useSetupText } from "./text";

/** The three features, each with a small moving picture. */
export const Welcome: React.FC<{ onStart: () => void }> = ({ onStart }) => {
  const words = useSetupText();
  const { i18n } = useTranslation();
  const { updateSetting } = useSettings();
  const preview = useOnboardingStore((s) => s.preview);
  const change = (code: string) => {
    i18n.changeLanguage(code);
    if (!preview) updateSetting("app_language", code);
  };
  const cards = [
    [words.dictate, words.dictateCard, <DictateDemo />],
    [words.correct, words.correctCard, <CorrectDemo />],
    [words.rewrite, words.rewriteCard, <RewriteDemo />],
  ] as const;
  return (
    <Frame
      corner={
        <AppLanguageMenu
          value={getSupportedLanguage(i18n.language) || "en"}
          onChange={change}
        />
      }
      note={words.onlyWhat}
      primary={
        <Button variant="primary" size="lg" onClick={onStart}>
          {words.start}
        </Button>
      }
    >
      <Title>{words.welcome}</Title>
      <p className="m-0 mt-[4px] text-ink-2">{words.welcomeSub}</p>
      <div className="mt-[24px] grid min-h-0 flex-1 grid-cols-3 gap-[14px]">
        {cards.map(([name, line, demo]) => (
          <section
            key={name}
            className="vp-card cut-corner flex min-h-0 flex-col bg-surface p-[16px]"
          >
            <div className="h-[130px] border-b border-line-strong pb-[12px] text-small">
              {demo}
            </div>
            <h2 className="m-0 mt-[14px] font-display text-[19px] font-[650]">
              {name}
            </h2>
            <p className="m-0 mt-[4px] text-small text-ink-2">{line}</p>
          </section>
        ))}
      </div>
    </Frame>
  );
};
