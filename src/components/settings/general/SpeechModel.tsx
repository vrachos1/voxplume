/* eslint-disable i18next/no-literal-string -- not yet translated */
// Which model does the listening, chosen where it is used.

import { useModelStore } from "@/stores/modelStore";
import { formatModelSize } from "@/lib/utils/format";
import { Button } from "../../ui/Button";
import { Dropdown } from "../../ui/Dropdown";
import { pickModel } from "../models/modelEntries";

export const SpeechModel = ({ onBrowse }: { onBrowse: () => void }) => {
  const { models, currentModel, downloadProgress } = useModelStore();
  const downloaded = models.filter((m) => m.is_downloaded);
  const current = models.find((m) => m.id === currentModel);
  const loading = Object.values(downloadProgress)[0];

  return (
    <div className="flex min-h-[52px] flex-wrap items-center justify-between gap-3 py-2">
      <span className="text-[14px] font-semibold">
        Speech model
        <span className="block text-[12.5px] font-normal text-ink-2">
          {loading
            ? `Downloading… ${Math.round(loading.percentage)}%`
            : current
              ? formatModelSize(current.size_mb)
              : "Nothing can be typed until you have one"}
        </span>
      </span>
      <span className="flex items-center gap-2">
        {downloaded.length > 0 && (
          <Dropdown
            tone="neutral"
            selectedValue={currentModel}
            placeholder="Choose a model"
            onSelect={pickModel}
            options={downloaded.map((m) => ({ value: m.id, label: m.name }))}
          />
        )}
        <Button
          size="sm"
          variant={downloaded.length ? "secondary" : "primary"}
          onClick={onBrowse}
        >
          Browse models
        </Button>
      </span>
    </div>
  );
};
