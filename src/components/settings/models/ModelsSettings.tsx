import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { RefreshCw } from "lucide-react";
import { Tooltip } from "@/components/ui/Tooltip";
import { useModelStore } from "@/stores/modelStore";
import {
  ModelTable,
  Note,
  useModelFilters,
  type TableSection,
} from "@/components/shared/modelTable/ModelTable";
import RetiredModelsNotice from "./RetiredModelsNotice";
import { ModelRow } from "./ModelRow";
import { LegendBody } from "./Legend";
import { Page } from "../../ui/Page";
import { Button } from "../../ui/Button";
import { pickModel, useModelEntries } from "./modelEntries";
import { InfoTooltip } from "../../ui/InfoTooltip";
import { formatModelSize } from "@/lib/utils/format";

const TITLE = "Speech models";
const BACK = "‹ Back";
const BEST = "Best for you";
const GET = "Download and use";
const LEGEND = "What the diamonds mean";

/** Past this many models on disk, the rest fold under "Show N more". */
const YOURS_LIMIT = 5;

/** How many models not yet downloaded show before "Show more". */
const FITS_LIMIT = 6;

/** Look for model files added outside Handy: quiet, beside its section's name. */
const Rescan: React.FC = () => {
  const { t } = useTranslation();
  const rescanning = useModelStore((s) => s.isRescanning);
  return (
    <Tooltip text={t("settings.models.rescan.tooltip")}>
      <button
        type="button"
        onClick={() => useModelStore.getState().rescanLocalModels()}
        disabled={rescanning}
        aria-label={t("settings.models.rescan.tooltip")}
        className="ms-[6px] grid size-[22px] cursor-pointer place-items-center rounded-full text-ink-3 hover:bg-wash hover:text-text disabled:cursor-default focus:outline-none focus-visible:ring-1 focus-visible:ring-logo-primary"
      >
        <RefreshCw
          className={`size-[12px] ${rescanning ? "animate-spin" : ""}`}
          aria-hidden="true"
        />
      </button>
    </Tooltip>
  );
};

interface ModelsSettingsProps {
  onBack: () => void;
  /** Where the languages are changed (General). */
  onChangeLanguages?: () => void;
}

/** Every speech model, opened from the page that uses one. */
export const ModelsSettings: React.FC<ModelsSettingsProps> = ({
  onBack,
  onChangeLanguages,
}) => {
  const { t } = useTranslation();
  const loading = useModelStore((s) => s.loading);
  const { facts, lists } = useModelEntries();
  const { filters, setFilters, searching, matches } = useModelFilters();
  const [more, setMore] = useState(false);
  const [allFits, setAllFits] = useState(false);

  if (loading) {
    return (
      <div className="w-full">
        <div className="flex items-center justify-center py-16">
          <div className="w-8 h-8 border-2 border-logo-primary border-t-transparent rounded-full animate-spin" />
        </div>
      </div>
    );
  }

  const keep = (xs: typeof lists.yours) => xs.filter(matches);
  const moreButton = !searching && lists.yours.length > YOURS_LIMIT && (
    <button
      type="button"
      onClick={() => setMore((m) => !m)}
      className="ms-[40px] mt-[2px] flex h-[28px] cursor-pointer items-center gap-[8px] rounded-[7px] px-[2px] text-small font-medium text-ink-2 hover:text-text focus:outline-none focus-visible:ring-1 focus-visible:ring-logo-primary"
    >
      {more
        ? t("settings.models.showFewer")
        : t("settings.models.showMore", {
            count: lists.yours.length - YOURS_LIMIT,
          })}
      <span
        aria-hidden="true"
        className={`inline-block size-[6px] shrink-0 border-e-[1.5px] border-b-[1.5px] border-current ${more ? "mt-[3px] -rotate-[135deg]" : "-mt-[3px] rotate-45"}`}
      />
    </button>
  );

  const sections: TableSection[] = searching
    ? [
        {
          key: "yours",
          label: t("settings.models.sections.yours"),
          rows: keep(lists.yours),
        },
        {
          key: "fits",
          label: t("settings.models.sections.fits"),
          rows: keep(lists.fits),
        },
        {
          key: "partial",
          label: t("modelTable.missingLanguage"),
          rows: keep(lists.partial),
        },
        {
          key: "untested",
          label: t("settings.models.sections.untested"),
          rows: filters.query.trim() ? keep(lists.untested) : [],
          note: t("settings.models.untestedNote"),
        },
      ]
    : [
        {
          key: "yours",
          label: (
            <>
              {t("settings.models.sections.yours")}
              <Rescan />
            </>
          ),
          rows: more ? lists.yours : lists.yours.slice(0, YOURS_LIMIT),
          after: lists.yours.length ? (
            moreButton
          ) : (
            <Note>{t("settings.models.emptyYours")}</Note>
          ),
        },
        {
          key: "fits",
          label: t("settings.models.sections.fits"),
          rows: allFits ? lists.fits : lists.fits.slice(0, FITS_LIMIT),
          after: lists.fits.length > FITS_LIMIT && (
            <button
              type="button"
              onClick={() => setAllFits(!allFits)}
              className="ms-[40px] mt-[4px] cursor-pointer text-small font-medium text-ink-2 hover:text-text"
            >
              {allFits
                ? t("settings.models.showFewer")
                : t("settings.models.showMore", {
                    count: lists.fits.length - FITS_LIMIT,
                  })}
            </button>
          ),
        },
        {
          key: "partial",
          label: t("modelTable.missingLanguage"),
          rows: allFits ? lists.partial : [],
        },
      ];
  // The best fit not yet here, offered until one is downloaded.
  const best = lists.yours.length ? undefined : lists.fits[0];

  return (
    <Page
      fill
      title={TITLE}
      sub="The models that turn your voice into text."
      end={
        <>
          {onChangeLanguages && (
            <Button variant="secondary" size="lg" onClick={onChangeLanguages}>
              {t("settings.models.changeLanguages")}
            </Button>
          )}
          <Button variant="secondary" size="lg" onClick={onBack}>
            {BACK}
          </Button>
        </>
      }
    >
      <div className="flex-none empty:hidden">
        <RetiredModelsNotice />
      </div>
      <>
        {best && (
          <div className="mb-[12px] flex flex-none flex-wrap items-center justify-between gap-3 border border-text bg-surface p-[12px]">
            <span>
              <span className="font-mono text-[11px] uppercase text-ink-2">
                {BEST}
              </span>
              <b className="block font-display text-[19px]">{best.name}</b>
              <span className="text-[12.5px] text-ink-2">
                {formatModelSize(best.sizeMb)}
              </span>
            </span>
            <Button onClick={() => pickModel(best.id)}>{GET}</Button>
          </div>
        )}
        <div className="flex min-h-[360px] flex-1 flex-col">
          <ModelTable
            grading={facts}
            filters={filters}
            setFilters={setFilters}
            // "Yours" always shows at rest; a search hides empty sections.
            sections={sections.filter(
              (s) => s.rows.length || (s.key === "yours" && !searching),
            )}
            renderRow={(e) => <ModelRow key={e.id} entry={e} />}
            actionsHead={<span className="font-mono text-[11px]">ACTION</span>}
            footer={
              !searching &&
              lists.untested.length > 0 && (
                <Note>
                  {t("settings.models.untestedHidden", {
                    count: lists.untested.length,
                  })}
                </Note>
              )
            }
            thinEdge
          />
        </div>
        <div className="flex flex-none items-center gap-[6px] pt-[8px] text-[12.5px] text-ink-2">
          {LEGEND}
          <InfoTooltip text={<LegendBody tier={facts.tier} />} />
        </div>
      </>
    </Page>
  );
};
