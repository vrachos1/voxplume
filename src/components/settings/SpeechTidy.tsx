import { useSettings } from "../../hooks/useSettings";
import { ToggleSwitch } from "../ui/ToggleSwitch";

const SWITCHES = [
  {
    key: "spoken_breaks",
    label: 'Say "new line"',
    description:
      'Said on its own, between pauses, "new line" or "new paragraph" (also "à la ligne") starts one. Not in terminals or while typing live, where it becomes a space.',
  },
  {
    key: "self_corrections",
    label: "Keep only your correction",
    description:
      '"Tuesday, no, Wednesday" becomes "Wednesday". Days, months and numbers only. History keeps what you said.',
  },
  {
    key: "tech_names",
    label: "Spell app names properly",
    description: "github becomes GitHub, linkedin becomes LinkedIn.",
  },
  {
    key: "number_digits",
    label: "Write numbers as digits",
    description:
      '"One thousand four hundred" becomes 1,400. English, from ten upwards.',
  },
] as const;

export const SpeechTidy = () => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  return (
    <>
      {SWITCHES.map(({ key, label, description }) => (
        <ToggleSwitch
          key={key}
          checked={getSetting(key) ?? key !== "self_corrections"}
          onChange={(value) => updateSetting(key, value)}
          isUpdating={isUpdating(key)}
          label={label}
          description={description}
          descriptionMode="tooltip"
          grouped={true}
        />
      ))}
    </>
  );
};
