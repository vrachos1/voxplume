/* eslint-disable i18next/no-literal-string -- names of checkers and pages not yet translated */
import { useState, type ReactNode } from "react";
import { commands, type Issue, type Pack } from "@/bindings";
import { Button } from "../../ui/Button";

/** The checked text with its mistakes underlined. */
const marked = (text: string, issues: Issue[]) => {
  const parts: ReactNode[] = [];
  let at = 0;
  issues.forEach((issue, index) => {
    const end = issue.start + issue.length;
    if (issue.start < at) return;
    parts.push(text.slice(at, issue.start));
    parts.push(
      <span
        key={index}
        className="bg-correction-wash underline decoration-correction decoration-2 underline-offset-4"
        title={issue.message}
      >
        {text.slice(issue.start, end)}
      </span>,
    );
    at = end;
  });
  parts.push(text.slice(at));
  return parts;
};

/** A box to paste a text into and check it with any downloaded checker. */
export const TryChecker = ({ packs }: { packs: Pack[] }) => {
  const [chosen, setChosen] = useState("harper-us");
  const [text, setText] = useState("");
  const [result, setResult] = useState<{
    text: string;
    issues: Issue[];
  } | null>(null);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState("");

  // Applies one change and moves the later marks along with the text.
  const accept = (index: number, replacement: string) => {
    if (!result) return;
    const issue = result.issues[index];
    let start = issue.start;
    const end = start + issue.length;
    // Removing words takes the space before them too.
    if (!replacement && result.text[start - 1] === " ") start -= 1;
    const next =
      result.text.slice(0, start) + replacement + result.text.slice(end);
    const shift = next.length - result.text.length;
    const issues = result.issues
      .filter(
        (other) => other.start >= end || other.start + other.length <= start,
      )
      .map((other) =>
        other.start >= end ? { ...other, start: other.start + shift } : other,
      );
    setText(next);
    setResult({ text: next, issues });
  };

  const reject = (index: number) =>
    result &&
    setResult({
      ...result,
      issues: result.issues.filter((_, other) => other !== index),
    });

  const check = async () => {
    setChecking(true);
    setError("");
    setResult(null);
    const found = await commands.checkText(chosen, text);
    if (found.status === "ok") setResult({ text, issues: found.data });
    else setError(found.error);
    setChecking(false);
  };

  return (
    <div className="space-y-2 pt-2 text-[13px]">
      <label className="flex items-center gap-2 font-semibold text-ink-2">
        Checker
        <select
          className="h-9 rounded-control border border-field-line bg-surface px-2 font-medium text-text"
          value={chosen}
          onChange={(event) => setChosen(event.target.value)}
        >
          {packs
            .filter((pack) => pack.installed)
            .map((pack) => (
              <option key={pack.id} value={pack.id}>
                {pack.code ? `${pack.language}: ${pack.name}` : pack.name}
              </option>
            ))}
        </select>
      </label>
      <textarea
        spellCheck={false}
        className="w-full min-h-28 rounded-control border border-field-line bg-surface p-3 font-display text-base"
        placeholder="Your text"
        value={text}
        dir="auto"
        onChange={(event) => setText(event.target.value)}
      />
      <Button size="sm" disabled={checking || !text.trim()} onClick={check}>
        {checking ? "Checking…" : "Check"}
      </Button>
      {error && <p className="font-semibold">{error}</p>}
      {result && result.issues.length === 0 && <p>No mistakes found.</p>}
      {result && result.issues.length > 0 && (
        <>
          <p
            className="select-text whitespace-pre-wrap border border-line-strong p-3 font-display text-base"
            dir="auto"
          >
            {marked(result.text, result.issues)}
          </p>
          <ul className="space-y-1">
            {result.issues.map((issue, index) => (
              <li key={index}>
                <span className="font-semibold">{issue.found}</span>
                {`: ${issue.message}`}
                {result.text === text && (
                  <span className="ms-2 inline-flex flex-wrap gap-2">
                    {issue.suggestions.map((word) => (
                      <Button
                        key={word}
                        size="sm"
                        variant="secondary"
                        onClick={() => accept(index, word)}
                      >
                        {`Accept: ${word || "remove it"}`}
                      </Button>
                    ))}
                    <Button
                      size="sm"
                      variant="secondary"
                      onClick={() => reject(index)}
                    >
                      Reject
                    </Button>
                  </span>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
};
