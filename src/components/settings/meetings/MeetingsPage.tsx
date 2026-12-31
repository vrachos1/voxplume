// Meetings recorded on this computer: the list, and the settings for them.

import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands, type Meeting, type MeetingList } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { Page } from "../../ui/Page";
import { MeetingSettings } from "./MeetingSettings";
import { MeetingView } from "./MeetingView";
import { clock } from "./format";

const STATE = {
  recording: "Recording",
  transcribing: "Writing it down…",
  done: "",
  failed: "Could not be written down",
} as const;

export const useMeetings = (query: string) => {
  const [list, setList] = useState<MeetingList | null>(null);
  const load = useCallback(
    () => commands.listMeetings(query).then(setList),
    [query],
  );
  useEffect(() => {
    load();
    const stop = listen("meetings-changed", () => load());
    return () => {
      stop.then((f) => f());
    };
  }, [load]);
  // The recording's clock.
  useEffect(() => {
    if (!list?.recording) return;
    const timer = setInterval(load, 1000);
    return () => clearInterval(timer);
  }, [list?.recording, load]);
  return list;
};

export const MeetingsPage = () => {
  const [tab, setTab] = useState<"list" | "settings">("list");
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [older, setOlder] = useState(false);
  const list = useMeetings(query);

  if (open) return <MeetingView id={open} onBack={() => setOpen(null)} />;

  const record = async () => {
    const result = list?.recording
      ? await commands.stopMeeting()
      : await commands.startMeeting();
    if (result.status === "error") notify({ title: result.error });
  };

  const weekAgo = Date.now() / 1000 - 7 * 86_400;
  const meetings = list?.meetings ?? [];
  const groups = [
    ["This week", meetings.filter((m) => m.started >= weekAgo)],
    ["Older", meetings.filter((m) => m.started < weekAgo)],
  ] as const;

  const row = (meeting: Meeting) => (
    <button
      key={meeting.id}
      type="button"
      disabled={meeting.state === "recording"}
      onClick={() => setOpen(meeting.id)}
      className="flex w-full cursor-pointer items-center justify-between gap-3 border-b border-line px-[10px] py-[9px] text-start disabled:cursor-default"
    >
      <span className="min-w-0 truncate font-semibold">
        {meeting.starred ? "★ " : ""}
        {meeting.title}
      </span>
      <span className="shrink-0 text-[12.5px] text-ink-2">
        {STATE[meeting.state] ||
          `${new Date(meeting.started * 1000).toLocaleDateString()} · ${clock(meeting.seconds)}`}
      </span>
    </button>
  );

  return (
    <Page
      title="Meetings"
      sub="Recorded and written down on this computer. Tell people you are recording."
      end={
        <Button
          size="lg"
          variant={list?.recording ? "secondary" : "primary"}
          onClick={record}
        >
          {list?.recording
            ? `■ Stop ${clock(list.recorded_seconds)}`
            : "● Record now"}
        </Button>
      }
    >
      <div
        role="tablist"
        className="mb-[12px] flex gap-[22px] border-b border-line"
      >
        {(["list", "settings"] as const).map((name) => (
          <button
            key={name}
            type="button"
            role="tab"
            aria-selected={tab === name}
            onClick={() => setTab(name)}
            className={`cursor-pointer pb-[7px] font-semibold ${
              tab === name ? "border-b-2 border-text" : "text-ink-2"
            }`}
          >
            {name === "list" ? "Recorded" : "Settings"}
          </button>
        ))}
      </div>
      {tab === "settings" ? (
        <MeetingSettings />
      ) : (
        <>
          <Input
            type="search"
            className="w-full"
            aria-label="Search every meeting"
            placeholder="Search every meeting"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {!meetings.length && (
            <p className="text-ink-2">
              {query ? "Nothing matches." : "No meetings yet."}
            </p>
          )}
          {groups.map(([name, rows]) => {
            if (!rows.length) return null;
            const folded = name === "Older" && !older && !query;
            return (
              <section key={name} className="mt-[10px]">
                <button
                  type="button"
                  aria-expanded={!folded}
                  disabled={name !== "Older"}
                  onClick={() => setOlder(!older)}
                  className="w-full border-b border-line-strong pb-[3px] text-start font-mono text-[11px] uppercase text-ink-2 enabled:cursor-pointer"
                >
                  {folded ? `› ${name} · ${rows.length}` : name}
                </button>
                {!folded && rows.map(row)}
              </section>
            );
          })}
        </>
      )}
    </Page>
  );
};
