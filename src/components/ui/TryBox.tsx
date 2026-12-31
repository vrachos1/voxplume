// Type a sentence and see what VoxPlume would make of it.

import { useState } from "react";
import { Button } from "./Button";
import { Input } from "./Input";

export const TryBox = ({
  label,
  placeholder,
  action,
  run,
}: {
  label: string;
  placeholder: string;
  action: string;
  run: (text: string) => Promise<string>;
}) => {
  const [text, setText] = useState("");
  const [result, setResult] = useState("");
  const [busy, setBusy] = useState(false);

  const go = async () => {
    setBusy(true);
    setResult(await run(text).catch((error) => String(error)));
    setBusy(false);
  };

  return (
    <div className="py-2">
      <div className="flex gap-2">
        <Input
          className="min-w-0 flex-1"
          aria-label={label}
          placeholder={placeholder}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && text.trim() && go()}
        />
        <Button size="sm" disabled={busy || !text.trim()} onClick={go}>
          {busy ? "…" : action}
        </Button>
      </div>
      {result && (
        <p className="m-0 mt-[6px] select-text whitespace-pre-wrap text-[13px] text-ink-2">
          {result}
        </p>
      )}
    </div>
  );
};
