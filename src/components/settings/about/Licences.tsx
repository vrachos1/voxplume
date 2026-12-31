/* eslint-disable i18next/no-literal-string -- not yet translated */
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../ui/Button";
import notice from "../../../../NOTICE?raw";
import licence from "../../../../LICENSE?raw";
import baseLicence from "../../../../LICENSE-MIT?raw";

// The licences of the code VoxPlume is built from require these notices to
// travel with the app. Do not remove them.
export const Licences = () => {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <div className="border-b border-line py-[10px]">
      <div className="flex items-center justify-between gap-3">
        <span>
          <b className="block">Open-source licences</b>
          <span className="text-[12.5px] text-ink-2">
            VoxPlume, transcribe.cpp, ggml and the base application
          </span>
        </span>
        <Button
          size="sm"
          variant="secondary"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? "Close" : "Read"}
        </Button>
      </div>
      {open && (
        <>
          <p className="text-xs text-ink-2">
            {t("settings.about.acknowledgments.ggml.details")}
          </p>
          <pre className="whitespace-pre-wrap text-xs text-ink-3">
            {[notice, baseLicence, licence].join("\n\n")}
          </pre>
        </>
      )}
    </div>
  );
};
