import { useState } from "react";
import { commands, type Word } from "@/bindings";
import { useSettings } from "../../hooks/useSettings";
import { Button } from "../ui/Button";
import { SettingContainer } from "../ui/SettingContainer";
import { Textarea } from "../ui/Textarea";

// Plain English until the design pass, like the rest of the new controls.
const TEXT = {
  latest: "Use my last dictation",
  apps: "Names of my apps",
  find: "Find words",
  none: "No new names found.",
  save: "Save ticked words",
};

/** Suggests words to save. Nothing is added until it is ticked. */
export const WordFinder = () => {
  const { getSetting, updateSetting } = useSettings();
  const [heard, setHeard] = useState("");
  const [meant, setMeant] = useState("");
  const [found, setFound] = useState<Word[] | null>(null);
  const [ticked, setTicked] = useState<string[]>([]);

  const show = (words: Word[], tickAll: boolean) => {
    setFound(words);
    setTicked(tickAll ? words.map((entry) => entry.word) : []);
  };

  const useLatest = async () => {
    const page = await commands.getHistoryEntries(null, 1);
    if (page.status === "ok") {
      const text = page.data.entries[0]?.transcription_text ?? "";
      setHeard(text);
      setMeant(text);
    }
  };

  const compare = async () =>
    show(await commands.suggestWordsFromCorrection(heard, meant), true);

  const scan = async () => {
    const names = await commands.findWordsOnPc();
    show(
      names.map((word) => ({ word, heard_as: [] })),
      false,
    );
  };

  const add = () => {
    const picked = (found ?? []).filter((entry) => ticked.includes(entry.word));
    updateSetting("words", [...(getSetting("words") ?? []), ...picked]);
    setFound(null);
    setHeard("");
    setMeant("");
  };

  return (
    <SettingContainer
      title="Find words to save"
      description="Correct a dictation and VoxPlume suggests the names you changed. Or let it read the names of your apps from the Start menu; only the names, on this PC."
      layout="stacked"
      grouped={true}
    >
      <div className="space-y-2">
        <div className="flex gap-2">
          <Button onClick={useLatest} variant="secondary" size="sm">
            {TEXT.latest}
          </Button>
          <Button onClick={scan} variant="secondary" size="sm">
            {TEXT.apps}
          </Button>
        </div>
        <Textarea
          className="w-full"
          value={heard}
          onChange={(event) => setHeard(event.target.value)}
          aria-label="What VoxPlume wrote"
          placeholder="What VoxPlume wrote"
        />
        <Textarea
          className="w-full"
          value={meant}
          onChange={(event) => setMeant(event.target.value)}
          aria-label="What you meant"
          placeholder="What you meant"
        />
        <Button onClick={compare} size="sm" disabled={!heard || !meant}>
          {TEXT.find}
        </Button>
        {found?.length === 0 && (
          <p className="text-sm text-ink-3">{TEXT.none}</p>
        )}
        {found && found.length > 0 && (
          <>
            <ul className="max-h-48 overflow-y-auto text-sm">
              {found.map((entry) => (
                <li key={entry.word}>
                  <label className="flex gap-2 py-0.5">
                    <input
                      type="checkbox"
                      checked={ticked.includes(entry.word)}
                      onChange={(event) =>
                        setTicked(
                          event.target.checked
                            ? [...ticked, entry.word]
                            : ticked.filter((word) => word !== entry.word),
                        )
                      }
                    />
                    {entry.word}
                    {entry.heard_as?.length
                      ? ` ← ${entry.heard_as.join(", ")}`
                      : ""}
                  </label>
                </li>
              ))}
            </ul>
            <Button onClick={add} size="sm" disabled={ticked.length === 0}>
              {TEXT.save}
            </Button>
          </>
        )}
      </div>
    </SettingContainer>
  );
};
