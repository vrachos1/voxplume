/* eslint-disable i18next/no-literal-string -- names of checkers and pages not yet translated */
// What was turned off from the correction card, and the way to turn it back on.

import { commands } from "@/bindings";
import { useSettings } from "../../../hooks/useSettings";
import { Button } from "../../ui/Button";
import { Block } from "../../ui/Page";

const COLOURS = [
  ["#e63030", "Spelling"],
  ["#2b63c9", "Grammar"],
  ["#8a5cc7", "Style"],
  ["#c77700", "Other"],
];

export const LineColours = () => (
  <p className="m-0 mt-[8px] flex flex-wrap gap-[18px] text-xs text-ink-2">
    {COLOURS.map(([colour, name]) => (
      <span key={name} className="flex items-center gap-[7px]">
        <span className="h-[2px] w-[22px]" style={{ background: colour }} />
        {name}
      </span>
    ))}
  </p>
);

/** "PronounVerbAgreement" and "EN_A_VS_AN" as words. */
const readable = (rule: string) =>
  rule.replace(/_/g, " ").replace(/([a-z])([A-Z])/g, "$1 $2");

export const TurnedOff = () => {
  const { settings, refreshSettings } = useSettings();
  const apps = settings?.quiet_apps ?? [];
  const rules = settings?.ignored_rules ?? [];
  if (apps.length + rules.length === 0) return null;

  const row = (key: string, text: string, back: () => Promise<unknown>) => (
    <div
      key={key}
      className="flex items-center gap-[10px] border-b border-line py-[8px]"
    >
      <span className="min-w-0 flex-1 truncate">{text}</span>
      <Button
        variant="secondary"
        size="sm"
        onClick={() => back().then(refreshSettings)}
      >
        Turn back on
      </Button>
    </div>
  );

  return (
    <Block label="Turned off">
      {apps.map((app) =>
        row(app, `No underlines in ${app}`, () =>
          commands.changeQuietAppsSetting(apps.filter((a) => a !== app)),
        ),
      )}
      {rules.map((rule) =>
        row(rule, readable(rule), () =>
          commands.changeIgnoredRulesSetting(rules.filter((r) => r !== rule)),
        ),
      )}
    </Block>
  );
};
