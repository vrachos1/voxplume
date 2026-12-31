/* eslint-disable i18next/no-literal-string -- not yet translated */
// What happens to music and calls while you talk.

import { useSettings } from "../../../hooks/useSettings";
import { Dropdown } from "../../ui/Dropdown";

export const OtherSound = () => {
  const { getSetting, updateSetting } = useSettings();
  const chosen = getSetting("mute_while_recording")
    ? "off"
    : getSetting("lower_while_recording")
      ? "lower"
      : "leave";

  return (
    <div className="flex min-h-[52px] items-center justify-between gap-3 py-2">
      <span className="text-[14px] font-semibold">Other sound</span>
      <Dropdown
        tone="neutral"
        selectedValue={chosen}
        onSelect={(value) => {
          updateSetting("mute_while_recording", value === "off");
          updateSetting("lower_while_recording", value === "lower");
        }}
        options={[
          { value: "leave", label: "Leave it" },
          { value: "lower", label: "Lower it" },
          { value: "off", label: "Turn it off" },
        ]}
      />
    </div>
  );
};
