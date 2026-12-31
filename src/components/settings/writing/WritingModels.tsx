// Every writing model, opened from the pages that use one.

import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type WritingModel } from "@/bindings";
import { WRITING_MODELS, gigabytes } from "@/lib/writingModels";
import { Button } from "../../ui/Button";
import { Page } from "../../ui/Page";
import { useProgress } from "../../onboarding/setup/Correct";

const TEXT = {
  title: "Writing models",
  sub: "They run on this computer; larger ones need more memory.",
  back: "‹ Back",
  download: "Download and use",
  use: "Use",
  used: "In use",
  remove: "Remove",
  cancel: "Cancel",
};

export const useWritingModels = () => {
  const [models, setModels] = useState<WritingModel[]>([]);
  const [error, setError] = useState("");
  const load = useCallback(async () => {
    const list = await commands.listWritingModels();
    if (list.status === "ok") setModels(list.data);
    else setError(list.error);
  }, []);
  useEffect(() => {
    load();
  }, [load]);
  return { models, load, error, setError };
};

export const WritingModels = ({ onBack }: { onBack: () => void }) => {
  const french = useTranslation().i18n.language.startsWith("fr");
  const { models, load, error, setError } = useWritingModels();
  const [busy, setBusy] = useState<string | null>(null);
  const progress = useProgress(busy !== null);

  const run = async (
    action: () => Promise<
      { status: "ok" } | { status: "error"; error: string }
    >,
  ) => {
    setError("");
    const result = await action();
    if (result.status === "error" && !/cancel/i.test(result.error))
      setError(result.error);
    await load();
  };

  const download = async (id: string) => {
    setBusy(id);
    await run(() => commands.downloadWritingModel(id));
    setBusy(null);
  };

  return (
    <Page
      title={TEXT.title}
      sub={TEXT.sub}
      end={
        <Button variant="secondary" size="lg" onClick={onBack}>
          {TEXT.back}
        </Button>
      }
    >
      {error && <p className="font-semibold">{error}</p>}
      <ul className="m-0 list-none p-0">
        {models.map((model) => (
          <li
            key={model.id}
            className="flex flex-wrap items-center justify-between gap-3 border-b border-line py-[10px]"
          >
            <span>
              <b>{WRITING_MODELS[model.id].name}</b>
              <span className="block text-[12.5px] text-ink-2">
                {`${gigabytes(model.size_kb)} · ${WRITING_MODELS[model.id][french ? "fr" : "en"]}`}
              </span>
            </span>
            <span className="flex gap-2">
              {busy === model.id ? (
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => commands.cancelCheckingDownload()}
                >
                  {`${TEXT.cancel} · ${Math.round(progress * 100)}%`}
                </Button>
              ) : !model.installed ? (
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={busy !== null}
                  onClick={() => download(model.id)}
                >
                  {TEXT.download}
                </Button>
              ) : (
                <>
                  <Button
                    size="sm"
                    variant={model.chosen ? "primary" : "secondary"}
                    aria-pressed={model.chosen}
                    onClick={() =>
                      run(() => commands.useWritingModel(model.id))
                    }
                  >
                    {model.chosen ? TEXT.used : TEXT.use}
                  </Button>
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={() =>
                      run(() => commands.removeWritingModel(model.id))
                    }
                  >
                    {TEXT.remove}
                  </Button>
                </>
              )}
            </span>
          </li>
        ))}
      </ul>
    </Page>
  );
};
