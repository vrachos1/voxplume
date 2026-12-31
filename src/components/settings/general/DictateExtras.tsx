/* eslint-disable i18next/no-literal-string -- not yet translated */
// Optional helpers around dictation, each off until wanted.

import { useSettings } from "../../../hooks/useSettings";
import { Dropdown } from "../../ui/Dropdown";
import { ToggleRow } from "../../ui/ToggleRow";

const SWITCHES = [
  [
    "stop_phrase",
    "Say “stop dictation” to stop",
    "Works with models marked Live dictation.",
  ],
  [
    "middle_click_dictation",
    "Start and stop with the middle mouse button",
    "The click still reaches the program under the pointer.",
  ],
  [
    "confirm_discard",
    "Ask before throwing away a long dictation",
    "After 30 seconds, the cancel key has to be pressed twice.",
  ],
  [
    "screen_names",
    "Use names on screen",
    "Names in the box you are typing in are expected. Some models only.",
  ],
  [
    "learn_fixes",
    "Learn from my fixes",
    "A name you correct just after dictating is added to My words.",
  ],
] as const;

export const DictateExtras = () => {
  const { getSetting, updateSetting } = useSettings();

  return (
    <>
      {SWITCHES.map(([key, name, about]) => (
        <ToggleRow
          key={key}
          name={name}
          about={about}
          on={getSetting(key) ?? false}
          onChange={(on) => updateSetting(key, on)}
        />
      ))}
    </>
  );
};

export const BackupMicrophone = () => {
  const { getSetting, updateSetting, audioDevices } = useSettings();
  const chosen = getSetting("backup_microphone") || "none";

  return (
    <div className="flex min-h-[52px] items-center justify-between gap-3 py-2">
      <span className="text-[14px] font-semibold">
        Backup microphone
        <span className="block text-[12.5px] font-normal text-ink-2">
          Used when the chosen one is not plugged in.
        </span>
      </span>
      <Dropdown
        tone="neutral"
        selectedValue={chosen}
        onSelect={(name) =>
          updateSetting("backup_microphone", name === "none" ? "" : name)
        }
        options={[
          { value: "none", label: "None" },
          ...audioDevices
            .filter((d) => d.name.toLowerCase() !== "default")
            .map((d) => ({ value: d.name, label: d.name })),
        ]}
      />
    </div>
  );
};
