/* eslint-disable i18next/no-literal-string -- not yet translated */
// How long meetings are kept, what is recorded, and which model writes them.

import { useState } from "react";
import { useSettings } from "../../../hooks/useSettings";
import { useModelStore } from "@/stores/modelStore";
import { Button } from "../../ui/Button";
import { Dropdown } from "../../ui/Dropdown";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { ModelsSettings } from "../models/ModelsSettings";

const Row = ({
  name,
  about,
  children,
}: {
  name: string;
  about?: string;
  children: React.ReactNode;
}) => (
  <div className="flex min-h-[52px] flex-wrap items-center justify-between gap-3 py-2">
    <span className="text-[14px] font-semibold">
      {name}
      {about && (
        <span className="block text-[12.5px] font-normal text-ink-2">
          {about}
        </span>
      )}
    </span>
    <span className="flex items-center gap-2">{children}</span>
  </div>
);

export const MeetingSettings = () => {
  const { getSetting, updateSetting } = useSettings();
  const models = useModelStore((s) => s.models);
  const [browsing, setBrowsing] = useState(false);

  if (browsing) return <ModelsSettings onBack={() => setBrowsing(false)} />;

  return (
    <SettingsGroup>
      <Row
        name="Speech model"
        about="A slower, more accurate one is fine here."
      >
        <Dropdown
          tone="neutral"
          selectedValue={getSetting("meeting_model") || "same"}
          onSelect={(id) =>
            updateSetting("meeting_model", id === "same" ? "" : id)
          }
          options={[
            { value: "same", label: "Same as Dictate" },
            ...models
              .filter((m) => m.is_downloaded)
              .map((m) => ({ value: m.id, label: m.name })),
          ]}
        />
        <Button size="sm" variant="secondary" onClick={() => setBrowsing(true)}>
          Browse models
        </Button>
      </Row>
      <Row name="What is recorded" about="No bot joins your call.">
        <Dropdown
          tone="neutral"
          selectedValue={getSetting("meeting_microphone_only") ? "mic" : "both"}
          onSelect={(value) =>
            updateSetting("meeting_microphone_only", value === "mic")
          }
          options={[
            { value: "both", label: "Microphone and call sound" },
            { value: "mic", label: "Microphone only" },
          ]}
        />
      </Row>
      <Row
        name="Keep meetings for"
        about="Then they go to the Recycle Bin. Starred ones stay."
      >
        <Dropdown
          tone="neutral"
          selectedValue={String(getSetting("meeting_keep_days") ?? 7)}
          onSelect={(days) => updateSetting("meeting_keep_days", Number(days))}
          options={[
            { value: "1", label: "1 day" },
            { value: "7", label: "7 days" },
            { value: "30", label: "30 days" },
            { value: "0", label: "For ever" },
          ]}
        />
      </Row>
    </SettingsGroup>
  );
};
