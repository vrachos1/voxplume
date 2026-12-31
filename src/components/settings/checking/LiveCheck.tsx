import { useSettings } from "../../../hooks/useSettings";
import { ToggleSwitch } from "../../ui/ToggleSwitch";

export const LiveCheck = ({ deep = false }: { deep?: boolean }) => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const on = getSetting("live_check") ?? true;

  return (
    <div>
      {!deep && (
        <ToggleSwitch
          checked={on}
          onChange={(enabled) => updateSetting("live_check", enabled)}
          isUpdating={isUpdating("live_check")}
          label="Underline mistakes as I write"
          description="Red lines appear under mistakes in the box you are typing in; click a marked word to fix or ignore it. Your text stays on this computer. Password boxes and terminals are left alone."
          descriptionMode="inline"
          grouped={true}
        />
      )}
      {deep && (
        <ToggleSwitch
          checked={getSetting("live_check_deep") ?? false}
          onChange={(enabled) => updateSetting("live_check_deep", enabled)}
          isUpdating={isUpdating("live_check_deep")}
          disabled={!on}
          label="Deep check with your writing model"
          description="Finds more, much slower. Needs a writing model (Rewrite page). After a 3 second pause it reads texts up to 600 characters and adds lines 10 to 25 seconds later. It uses about 3 GB of memory while it works, and some of its suggestions are wrong."
          descriptionMode="inline"
          grouped={true}
        />
      )}
    </div>
  );
};
