/* eslint-disable i18next/no-literal-string -- not yet translated */
// A different tone in a chosen program.

import { useState } from "react";
import { useSettings } from "../../../hooks/useSettings";
import { Button } from "../../ui/Button";
import { Dropdown } from "../../ui/Dropdown";
import { Input } from "../../ui/Input";
import { Block } from "../../ui/Page";

export const AppTones = () => {
  const { getSetting, updateSetting } = useSettings();
  const tones = getSetting("app_tones") ?? [];
  const prompts = getSetting("post_process_prompts") ?? [];
  const [app, setApp] = useState("");
  const [tone, setTone] = useState("voxplume_professional");

  const add = () => {
    const name = app.trim().toLowerCase();
    if (!name) return;
    const exe = name.endsWith(".exe") ? name : `${name}.exe`;
    updateSetting("app_tones", [
      ...tones.filter((t) => t.app.toLowerCase() !== exe),
      { app: exe, prompt_id: tone },
    ]);
    setApp("");
  };

  return (
    <Block label="Another tone in some programs" className="mt-[18px]">
      {tones.map((t) => (
        <div
          key={t.app}
          className="flex items-center justify-between gap-3 border-b border-line py-[8px]"
        >
          <span className="truncate">{t.app}</span>
          <span className="flex items-center gap-3 text-ink-2">
            {prompts.find((p) => p.id === t.prompt_id)?.name}
            <Button
              size="sm"
              variant="secondary"
              onClick={() =>
                updateSetting(
                  "app_tones",
                  tones.filter((other) => other.app !== t.app),
                )
              }
            >
              Remove
            </Button>
          </span>
        </div>
      ))}
      <div className="mt-[10px] flex flex-wrap gap-2">
        <Input
          className="min-w-[180px] flex-1"
          aria-label="Program name"
          placeholder="Program name, like outlook"
          value={app}
          onChange={(e) => setApp(e.target.value)}
        />
        <Dropdown
          tone="neutral"
          selectedValue={tone}
          onSelect={setTone}
          options={prompts.map((p) => ({ value: p.id, label: p.name }))}
        />
        <Button size="sm" disabled={!app.trim()} onClick={add}>
          Add
        </Button>
      </div>
    </Block>
  );
};
