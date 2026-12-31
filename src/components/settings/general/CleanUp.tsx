/* eslint-disable i18next/no-literal-string -- not yet translated */
// One switch for tidying what was said, with each rule behind "Choose what".

import { useState } from "react";
import { useSettings } from "../../../hooks/useSettings";
import { Button } from "../../ui/Button";
import { InfoTooltip } from "../../ui/InfoTooltip";
import { Switch } from "../../ui/Switch";
import { FillerWordRemoval } from "../FillerWordRemoval";
import { SpeechTidy } from "../SpeechTidy";

/** Each rule, and whether it starts on. */
const RULES = [
  ["filler_word_removal_enabled", true],
  ["spoken_breaks", true],
  ["self_corrections", false],
  ["tech_names", true],
  ["number_digits", true],
] as const;

export const CleanUp = () => {
  const { getSetting, updateSetting } = useSettings();
  const [open, setOpen] = useState(false);
  const on = RULES.some(([key, starts]) => getSetting(key) ?? starts);

  return (
    <div>
      <div className="flex min-h-[52px] flex-wrap items-center justify-between gap-3 py-2">
        <span className="flex items-center gap-[6px] text-[14px] font-semibold">
          Clean up what I say
          <InfoTooltip text="Ums, repeats, numbers, new lines and app names." />
        </span>
        <span className="flex items-center gap-3">
          <Button
            size="sm"
            variant="secondary"
            aria-expanded={open}
            onClick={() => setOpen(!open)}
          >
            {open ? "Close" : "Choose what"}
          </Button>
          <Switch
            checked={on}
            ariaLabel="Clean up what I say"
            onChange={(value) =>
              RULES.forEach(([key, starts]) =>
                updateSetting(key, value && starts),
              )
            }
          />
        </span>
      </div>
      {open && (
        <div className="ms-[14px] border-s border-line ps-[14px]">
          <FillerWordRemoval descriptionMode="tooltip" grouped={true} />
          <SpeechTidy />
        </div>
      )}
    </div>
  );
};
