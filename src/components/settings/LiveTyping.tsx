import { useModelStore } from "../../stores/modelStore";
import { useSettings } from "../../hooks/useSettings";
import { ToggleSwitch } from "../ui/ToggleSwitch";

export const LiveTyping = () => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const model = useModelStore((state) =>
    state.models.find((m) => m.id === state.currentModel),
  );
  const enabled = getSetting("live_typing") ?? false;
  const cannot = model !== undefined && !model.supports_streaming;

  return (
    <ToggleSwitch
      checked={enabled && !cannot}
      onChange={(enabled) => updateSetting("live_typing", enabled)}
      isUpdating={isUpdating("live_typing")}
      disabled={cannot}
      label="Live dictation"
      description={
        cannot
          ? `${model.name} can't do live dictation. Pick a model marked Live dictation in Models.`
          : "Your words appear while you talk, in your text box and in the recording bubble. Off: they appear when you stop. Tap the shortcut instead of holding it: nothing is typed while Ctrl is held."
      }
      grouped={true}
    />
  );
};
