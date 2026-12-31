// Rewriting text with the model on this computer.
// The design is made separately.

import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useSettings } from "../../../hooks/useSettings";
import { TextModelCard } from "./TextModelCard";
import { TonesPanel } from "./TonesPanel";
import { WritingModels } from "./WritingModels";
import { Keys, keyText } from "../../ui/Page";

// The Microsoft Store requires a way to report what the AI wrote. Nothing is
// sent by itself: the page opens and the user writes what they choose to.
const REPORT =
  "https://github.com/vrachos1/voxplume/issues/new?title=AI%20text%20report";

const TEXT = {
  ai: "Rewriting uses AI and can get things wrong.",
  report: "Report AI text",
  title: "Rewrite",
  how: (keys: string) =>
    `In any app, put your cursor in a line (or select text) and press ${keys}. The tone picked below is used.`,
};

export const WritingPage = () => {
  const { getSetting } = useSettings();
  const [browsing, setBrowsing] = useState(false);
  const keys = keyText(
    getSetting("bindings")?.rewrite_selection?.current_binding,
  );

  if (browsing) return <WritingModels onBack={() => setBrowsing(false)} />;

  return (
    <TonesPanel
      title={TEXT.title}
      sub={TEXT.how(keys)}
      end={<Keys>{keys}</Keys>}
      card={
        <div className="border-b border-line-strong pb-3">
          <TextModelCard onBrowse={() => setBrowsing(true)} />
          <p className="mt-2 text-[12.5px] text-ink-2">
            {TEXT.ai}{" "}
            <button className="underline" onClick={() => openUrl(REPORT)}>
              {TEXT.report}
            </button>
          </p>
        </div>
      }
    />
  );
};
