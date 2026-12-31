import { useModelStore } from "../../stores/modelStore";
import { useSettings } from "../../hooks/useSettings";
import { Dropdown } from "../ui/Dropdown";
import { SettingContainer } from "../ui/SettingContainer";
import { ShortcutInput } from "./ShortcutInput";

export const SecondModel = () => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const models = useModelStore((state) => state.models);
  const current = useModelStore((state) => state.currentModel);
  const chosen = getSetting("secondary_model") ?? "";

  const options = [
    { value: "", label: "None" },
    ...models
      .filter((model) => model.is_downloaded && model.id !== current)
      .map((model) => ({ value: model.id, label: model.name })),
  ];

  return (
    <>
      <SettingContainer
        title="Second model"
        description="A second downloaded model with its own shortcut, for another language or more accuracy. Pressing that shortcut while you are talking switches this dictation to it (not with a live model). Loading it takes a moment the first time."
        descriptionMode="tooltip"
        grouped={true}
      >
        <Dropdown
          options={options}
          selectedValue={chosen}
          onSelect={(value) => updateSetting("secondary_model", value)}
          disabled={isUpdating("secondary_model")}
        />
      </SettingContainer>
      {chosen && (
        <ShortcutInput shortcutId="transcribe_secondary" grouped={true} />
      )}
    </>
  );
};
