import React from "react";
import { useTranslation } from "react-i18next";
import type { CatalogModel } from "@handy-computer/models";
import { Tooltip } from "@/components/ui/Tooltip";
import { GradeChip, ratingOf } from "@/components/shared/GradeChip";
import { Rating } from "@/components/shared/Rating";
import { SpeedBars, speedLevel } from "@/components/shared/SpeedBars";
import { languageName } from "@/lib/constants/languages";
import { formatModelSize } from "@/lib/utils/format";
import type { Grading } from "@/lib/models/grading";

/** One language gets its own grade; several share one overall grade. */
export const gradeMode = (langs: string[]) =>
  langs.length > 1 ? "overall" : "each";

/** The accuracy, speed and size columns: the same grid in heads and rows. */
export const columnsClass = () => "grid-cols-[64px_48px_52px] gap-x-[8px]";

/** A row's grid: mark, name, columns, and the delete/stop slot if any. */
export const rowGrid = (actions: boolean) =>
  `grid ${actions ? "grid-cols-[18px_minmax(0,1fr)_auto_164px] max-[832px]:grid-cols-[18px_minmax(0,1fr)_auto_122px]" : "grid-cols-[18px_minmax(0,1fr)_auto]"} items-center gap-x-[10px]`;

export const CODE_CLASS =
  "text-tag font-semibold leading-[14px] tracking-[0.02em] text-ink-3 uppercase";

/** A part's view-transition name (onboarding's moves), or nothing. */
export type VtName = (part?: string) => Record<string, string> | undefined;

/** The column heads: accuracy, speed, size. */
export const Codes: React.FC<{ vt?: VtName }> = ({ vt }) => {
  const { t } = useTranslation();
  return (
    <span
      {...vt?.("c")}
      className={`grid items-center justify-items-center ${columnsClass()}`}
    >
      <span className={CODE_CLASS}>{t("modelTable.accuracy")}</span>
      <span className={CODE_CLASS}>{t("modelTable.speed")}</span>
      <span className={CODE_CLASS}>{t("modelTable.size")}</span>
    </span>
  );
};

/** Tooltip for a grade chip: what the letter means, or why there's no grade. */
export const GradeTip: React.FC<{
  grading: Grading;
  model: CatalogModel | undefined;
  /** The languages the chip grades: one, or all of yours. */
  langs: string[];
  children: React.ReactElement;
}> = ({ grading, model, langs, children }) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const nameOf = (l: string) => languageName(l, ui);
  const list = (codes: string[]) =>
    new Intl.ListFormat(ui, { type: "conjunction" }).format(codes.map(nameOf));
  const one = langs.length === 1;
  const grade = one ? grading.grade(model, langs[0]) : grading.overall(model);
  const key = (k: string) => `modelTable.rubric.${k}`;
  const said = (letter: typeof grade.letter, label: string) => {
    const value = ratingOf(letter, label);
    return value == null ? label : `${value.toLocaleString(ui)}/5`;
  };
  const miss = langs.filter((l) => grading.grade(model, l).unsupported);
  let text: React.ReactNode;
  if (!model) text = t(key("unrated"), { language: list(langs) });
  else if (miss.length) text = t(key("unsupported"), { language: list(miss) });
  else if (grade.letter === "none")
    text = t(key("unrated"), { language: list(langs) });
  else text = t(key(`meaning.${grade.letter}`));
  // Per-language breakdown as text (chip greys don't work on the tooltip);
  // letters and +/− in separate columns so they line up.
  const breakdown = !one && (
    <span className="mt-[6px] grid grid-cols-[1fr_auto] items-center gap-x-[16px]">
      {langs.map((l) => {
        const own = grading.grade(model, l);
        return (
          <React.Fragment key={l}>
            <span>{nameOf(l)}</span>
            <Rating
              value={ratingOf(own.letter, own.label)}
              empty={own.label}
              className="text-inherit!"
            />
          </React.Fragment>
        );
      })}
    </span>
  );
  return (
    <Tooltip
      title={
        one
          ? t(key(grade.letter !== "none" ? "gradeTitle" : "accuracyTitle"), {
              language: nameOf(langs[0]),
              grade: said(grade.letter, grade.label),
            })
          : t(key(grade.letter !== "none" ? "overallTitle" : "overall"), {
              grade: said(grade.letter, grade.label),
            })
      }
      text={
        <>
          {text}
          {breakdown}
        </>
      }
    >
      {children}
    </Tooltip>
  );
};

/** How fast, in words: a benchmark band, never measured seconds. */
export const useSpeedWords = () => {
  const { t } = useTranslation();
  return (wait: number | undefined, preview = false) =>
    wait == null
      ? t("modelTable.speedUntested")
      : t(
          `modelTable.${preview ? "speedWordsPreview" : "speedWords"}.${speedLevel(wait)}`,
        );
};

/** Tooltip for the speed bars, shaped like the grade hint. */
export const SpeedTip: React.FC<{
  grading: Grading;
  model: CatalogModel | undefined;
  /** It previews your words while you talk. */
  streaming: boolean;
  className?: string;
  children: React.ReactElement;
}> = ({ grading, model, streaming, className, children }) => {
  const { t } = useTranslation();
  const key = (k: string) => `modelTable.rubric.${k}`;
  const wait = grading.wait(model);
  const level = speedLevel(wait);
  return (
    <Tooltip
      className={className}
      title={
        wait == null
          ? t("modelTable.speed")
          : t(key("speedTitle"), { speed: t(key(`speedName.${level}`)) })
      }
      text={
        wait == null
          ? t(key("untimed"))
          : streaming
            ? t(key("speedPreview"), {
                meaning: t(key(`speedMeaning.${level}`)),
              })
            : t(key(`speedMeaning.${level}`))
      }
    >
      {children}
    </Tooltip>
  );
};

/** A row's grade, speed and size cells. */
export const Values: React.FC<{
  grading: Grading;
  model: CatalogModel | undefined;
  streaming: boolean;
  sizeMb: number;
  vt?: VtName;
}> = ({ grading, model, streaming, sizeMb, vt }) => {
  const { langs } = grading;
  return (
    <span
      {...vt?.("g")}
      className={`grid items-center justify-items-center ${columnsClass()}`}
    >
      {gradeMode(langs) === "each" ? (
        langs.map((l) => {
          const g = grading.grade(model, l);
          return (
            <GradeTip key={l} grading={grading} model={model} langs={[l]}>
              <span className="inline-grid">
                <GradeChip letter={g.letter} label={g.label} />
              </span>
            </GradeTip>
          );
        })
      ) : (
        <GradeTip grading={grading} model={model} langs={langs}>
          <span className="inline-grid">
            <GradeChip
              letter={grading.overall(model).letter}
              label={grading.overall(model).label}
            />
          </span>
        </GradeTip>
      )}
      <SpeedTip grading={grading} model={model} streaming={streaming}>
        <span className="inline-grid h-[22px] place-items-center">
          <SpeedBars
            level={
              grading.wait(model) == null
                ? undefined
                : speedLevel(grading.wait(model))
            }
          />
        </span>
      </SpeedTip>
      <span
        {...vt?.("s")}
        className="whitespace-nowrap text-label tabular-nums text-ink-3"
      >
        {sizeMb > 0 ? formatModelSize(sizeMb) : "—"}
      </span>
    </span>
  );
};
