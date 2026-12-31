/* eslint-disable i18next/no-literal-string -- not yet translated */
// One meeting: the main points, or what was said, with its sound underneath.

import { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { commands, type Meeting } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { Page } from "../../ui/Page";
import { copyToClipboard } from "../history/clipboard";
import { Transcript } from "./Transcript";
import { clock } from "./format";

export const MeetingView = ({
  id,
  onBack,
}: {
  id: string;
  onBack: () => void;
}) => {
  const [meeting, setMeeting] = useState<Meeting | null>(null);
  const [tab, setTab] = useState<"overview" | "transcript">("overview");
  const [sound, setSound] = useState("");
  const [busy, setBusy] = useState(false);
  const [sure, setSure] = useState(false);
  const player = useRef<HTMLAudioElement>(null);

  const load = useCallback(async () => {
    const result = await commands.getMeeting(id);
    if (result.status === "ok") setMeeting(result.data);
  }, [id]);

  useEffect(() => {
    load();
    const stop = listen("meetings-changed", () => load());
    return () => {
      stop.then((f) => f());
    };
  }, [load]);

  useEffect(() => {
    if (meeting?.state !== "done") return;
    commands.getMeetingAudio(id).then((result) => {
      if (result.status === "ok") setSound(convertFileSrc(result.data));
    });
  }, [id, meeting?.state]);

  if (!meeting) return null;
  const lines = meeting.lines ?? [];

  const report = (result: { status: string; error?: string }) => {
    if (result.status === "error") notify({ title: result.error ?? "Error" });
  };
  const save = (title: string, starred: boolean) =>
    commands.updateMeeting(id, title, starred).then(report);
  const play = (at: number) => {
    if (!player.current) return;
    player.current.currentTime = at;
    player.current.play();
  };

  return (
    <Page
      title={meeting.title}
      sub={`${new Date(meeting.started * 1000).toLocaleString()} · ${clock(meeting.seconds)}`}
      end={
        <Button variant="secondary" size="lg" onClick={onBack}>
          ‹ All meetings
        </Button>
      }
    >
      <div className="flex flex-wrap gap-2">
        <Input
          key={meeting.title}
          className="min-w-[200px] flex-1"
          aria-label="Meeting name"
          defaultValue={meeting.title}
          onBlur={(e) => save(e.target.value, meeting.starred)}
        />
        <Button
          size="sm"
          variant={meeting.starred ? "primary" : "secondary"}
          aria-pressed={meeting.starred}
          onClick={() => save(meeting.title, !meeting.starred)}
        >
          Star
        </Button>
        <Button
          size="sm"
          variant="secondary"
          disabled={!lines.length}
          onClick={() =>
            copyToClipboard(
              lines
                .map(
                  (l) =>
                    `${clock(l.at)} ${l.you ? "You" : "Others"}: ${l.text}`,
                )
                .join("\n"),
            )
          }
        >
          Copy all
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onBlur={() => setSure(false)}
          onClick={async () => {
            if (!sure) return setSure(true);
            const result = await commands.deleteMeeting(id);
            report(result);
            if (result.status === "ok") onBack();
          }}
        >
          {sure ? "Press again" : "Delete"}
        </Button>
      </div>
      {meeting.state === "transcribing" && (
        <p className="text-ink-2">
          Writing it down… a long meeting takes a while. You can leave this
          page.
        </p>
      )}
      {meeting.state === "failed" && (
        <p className="flex items-center gap-3">
          It could not be written down. Check that a speech model is chosen.
          <Button
            size="sm"
            onClick={() => commands.retryMeeting(id).then(report)}
          >
            Try again
          </Button>
        </p>
      )}
      {meeting.state === "done" && (
        <>
          <div
            role="tablist"
            className="my-[12px] flex gap-[22px] border-b border-line"
          >
            {(["overview", "transcript"] as const).map((name) => (
              <button
                key={name}
                type="button"
                role="tab"
                aria-selected={tab === name}
                onClick={() => setTab(name)}
                className={`cursor-pointer pb-[7px] font-semibold capitalize ${
                  tab === name ? "border-b-2 border-text" : "text-ink-2"
                }`}
              >
                {name}
              </button>
            ))}
          </div>
          {!lines.length ? (
            <p className="text-ink-2">No speech was heard in this recording.</p>
          ) : tab === "transcript" ? (
            <Transcript lines={lines} onPlay={play} />
          ) : (
            <div>
              {meeting.summary ? (
                <p className="m-0 select-text whitespace-pre-wrap border border-line bg-surface p-[14px]">
                  {meeting.summary}
                </p>
              ) : null}
              <div className="mt-[10px]">
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={busy}
                  onClick={async () => {
                    setBusy(true);
                    report(await commands.summariseMeeting(id));
                    setBusy(false);
                  }}
                >
                  {busy
                    ? "Summarising…"
                    : meeting.summary
                      ? "Summarise again"
                      : "Summarise and list to-dos"}
                </Button>
              </div>
            </div>
          )}
          {sound && (
            <audio
              ref={player}
              src={sound}
              controls
              preload="metadata"
              className="sticky bottom-0 mt-[14px] w-full"
            />
          )}
        </>
      )}
    </Page>
  );
};
