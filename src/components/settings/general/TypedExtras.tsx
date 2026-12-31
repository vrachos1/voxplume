/* eslint-disable i18next/no-literal-string -- not yet translated */
// Things said aloud that are swapped for something else. Off until wanted.

import { useState } from "react";
import { useSettings } from "../../../hooks/useSettings";
import { Input } from "../../ui/Input";
import { ToggleRow } from "../../ui/ToggleRow";

export const TypedExtras = () => {
  const { getSetting, updateSetting } = useSettings();
  const [signature, setSignature] = useState(getSetting("signature") ?? "");

  return (
    <>
      <div className="py-2">
        <span className="text-[14px] font-semibold">Signature</span>
        <span className="block text-[12.5px] text-ink-2">
          Say “add my signature” and this is typed. Leave empty to turn off.
        </span>
        <Input
          className="mt-[8px] w-full"
          aria-label="Signature"
          value={signature}
          onChange={(e) => setSignature(e.target.value)}
          onBlur={() => updateSetting("signature", signature)}
        />
      </div>
      <ToggleRow
        name="Say “my clipboard”"
        about="What you copied is typed in its place."
        on={getSetting("say_clipboard") ?? false}
        onChange={(on) => updateSetting("say_clipboard", on)}
      />
    </>
  );
};
