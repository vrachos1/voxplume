/* eslint-disable i18next/no-literal-string -- names of checkers and pages not yet translated */
import { useState } from "react";
import type { Pack } from "@/bindings";
import { allLanguages, kindsOf, languageName } from "@/lib/checkers";
import { Button } from "../../ui/Button";
import { ListPanel, ListRow, ListSection } from "../../ui/ListPanel";
import { Page } from "../../ui/Page";

interface Props {
  packs: Pack[];
  mine: string[];
  onChoose: (code: string) => void;
  onBack: () => void;
}

/** Every language there is a checker for, with the best it can get. */
export const AddLanguage = ({ packs, mine, onChoose, onBack }: Props) => {
  const [query, setQuery] = useState("");
  const rows = allLanguages(packs)
    .filter((code) => !mine.includes(code))
    .map((code) => ({
      code,
      name: languageName(code, "en"),
      kinds: kindsOf(packs, code),
    }))
    .filter((row) =>
      row.name.toLowerCase().includes(query.trim().toLowerCase()),
    )
    .sort((a, b) => a.name.localeCompare(b.name));
  return (
    <Page
      title="Add a language"
      end={
        <Button size="sm" variant="secondary" onClick={onBack}>
          ‹ Languages
        </Button>
      }
    >
      <ListPanel
        query={query}
        onQuery={setQuery}
        placeholder="Search a language"
      >
        <ListSection label="Language and the best it can get">
          {rows.map(({ code, name, kinds }) => (
            <ListRow key={code} className="!px-0">
              <b className="w-[38%]">{name}</b>
              <span className="flex-1">
                {kinds.includes("tool")
                  ? "LanguageTool: spelling and grammar"
                  : kinds.includes("builtIn")
                    ? "Built-in: spelling and grammar"
                    : "Word list: spelling only"}
              </span>
              <Button
                size="sm"
                variant="secondary"
                onClick={() => onChoose(code)}
              >
                Choose
              </Button>
            </ListRow>
          ))}
          {!rows.length && (
            <li className="py-5 text-ink-2">No language matches.</li>
          )}
        </ListSection>
      </ListPanel>
    </Page>
  );
};
