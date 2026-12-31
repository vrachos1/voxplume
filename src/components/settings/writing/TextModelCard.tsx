// The writing model in use, and the way to the others.

import { WRITING_MODELS } from "@/lib/writingModels";
import { Button } from "../../ui/Button";
import { InfoTooltip } from "../../ui/InfoTooltip";
import { useWritingModels } from "./WritingModels";

const TEXT = {
  title: "Writing model",
  help: "Used by Ctrl+Shift+E, the tones, your own rewrite skills, Smart suggestions and meeting summaries.",
  none: "None yet",
  browse: "Browse models",
};

export const TextModelCard = ({ onBrowse }: { onBrowse: () => void }) => {
  const { models } = useWritingModels();
  const used = models.find((m) => m.chosen && m.installed);

  return (
    <section className="flex flex-wrap items-center justify-between gap-3 py-[6px] text-sm">
      <h2 className="flex items-center gap-[6px] font-semibold">
        {TEXT.title}
        <InfoTooltip text={TEXT.help} />
      </h2>
      <span className="flex items-center gap-3">
        <span className="text-ink-2">
          {used ? WRITING_MODELS[used.id].name : TEXT.none}
        </span>
        <Button
          size="sm"
          variant={used ? "secondary" : "primary"}
          onClick={onBrowse}
        >
          {TEXT.browse}
        </Button>
      </span>
    </section>
  );
};
