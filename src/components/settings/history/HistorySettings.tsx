import React, { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";
import { FileAudio, FilePlus, FolderOpen, Star } from "lucide-react";
import { useTranslation } from "react-i18next";
import { notify } from "@/stores/noticeStore";
import {
  commands,
  events,
  type HistoryEntry,
  type HistoryUpdatePayload,
} from "@/bindings";
import { useOsType } from "@/hooks/useOsType";
import {
  useTranscriptionJobsStore,
  type ActiveJobStatus,
} from "@/stores/transcriptionJobsStore";
import { formatDateTime } from "@/utils/dateFormat";
import { AudioPlayer, AudioPlayerGroup } from "../../ui/AudioPlayer";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { ToggleRow } from "../../ui/ToggleRow";
import { useSettings } from "../../../hooks/useSettings";
import { HistoryLimit } from "../HistoryLimit";
import { RecordingRetentionPeriodSelector } from "../RecordingRetentionPeriod";
import { Page } from "../../ui/Page";
import { copyToClipboard } from "./clipboard";
import {
  pickAndTranscribeFiles,
  useFileReadsStore,
  type FileRead,
} from "./transcribeFiles";

const PAGE_SIZE = 30;

const TEXT = {
  intro: "What you dictated and the files you transcribed, newest first.",
  search: "Search your dictations",
  starred: "Starred",
  today: "Today",
  yesterday: "Yesterday",
  week: "This week",
  older: "Older",
  nothing: "Nothing matches.",
  typed: "Typed",
  heard: "As heard",
  showAll: (count: number) => `Show all ${count} words`,
  showLess: "Show less",
  keeping: "Keeping",
  count: "Count my words",
  countAbout:
    "Home shows how much you dictated this week. Only the number is kept.",
  everything: "Delete everything",
  clear: "Clear all…",
  sure: "Press again to delete all",
  copy: "Copy",
  copied: "Copied",
  star: "Star",
  again: "Re-transcribe",
  stop: "Cancel",
  erase: "Delete",
};

const CountWords = () => {
  const { getSetting, updateSetting } = useSettings();
  return (
    <ToggleRow
      name={TEXT.count}
      about={TEXT.countAbout}
      on={getSetting("count_words") ?? false}
      onChange={(on) => updateSetting("count_words", on)}
    />
  );
};

const ClearHistory = () => {
  const [sure, setSure] = useState(false);
  return (
    <div className="flex min-h-[52px] items-center justify-between gap-3 py-2">
      <span className="text-[14px] font-semibold">{TEXT.everything}</span>
      <Button
        size="sm"
        variant="secondary"
        onBlur={() => setSure(false)}
        onClick={async () => {
          if (!sure) return setSure(true);
          setSure(false);
          await commands.clearHistory();
        }}
      >
        {sure ? TEXT.sure : TEXT.clear}
      </Button>
    </div>
  );
};

const DAYS = [TEXT.today, TEXT.yesterday, TEXT.week, TEXT.older];

/** Which group a time in seconds belongs to. */
const dayOf = (seconds: number) => {
  const midnight = new Date();
  midnight.setHours(0, 0, 0, 0);
  if (seconds * 1000 >= midnight.getTime()) return TEXT.today;
  midnight.setDate(midnight.getDate() - 1);
  if (seconds * 1000 >= midnight.getTime()) return TEXT.yesterday;
  midnight.setDate(midnight.getDate() - 5);
  return seconds * 1000 >= midnight.getTime() ? TEXT.week : TEXT.older;
};

// A longer text is cut until asked for.
const SHORT = 260;

/** What was typed: the rewritten text where there is one. */
const typedOf = (entry: HistoryEntry) =>
  entry.post_processed_text?.trim() || entry.transcription_text.trim();

// The pulse of an entry's text while it's being transcribed.
const TRANSCRIBE_PULSE = {
  animation: "transcribe-pulse 3s ease-in-out infinite",
};

const TranscribePulseKeyframes: React.FC = () => (
  <style>{`
    @keyframes transcribe-pulse {
      0%, 100% { color: var(--color-ink-3); }
      50% { color: var(--color-text); }
    }
  `}</style>
);

// A dropped or picked file while its audio is read, before it's an entry.
const FileReadRow: React.FC<{ read: FileRead }> = ({ read }) => {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-2 border-b border-line-strong py-3">
      <span
        className="flex items-center gap-1 min-w-0 h-7 text-sm text-ink-3"
        title={read.name}
      >
        <FileAudio width={14} height={14} className="shrink-0" />
        <span className="truncate">{read.name}</span>
      </span>
      <p className="italic text-sm w-full" style={TRANSCRIBE_PULSE}>
        <TranscribePulseKeyframes />
        {t("settings.history.readingFile")}
      </p>
    </div>
  );
};

interface HeaderButtonProps {
  onClick: () => void;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  primary?: boolean;
}

const HeaderButton: React.FC<HeaderButtonProps> = ({
  onClick,
  label,
  icon: Icon,
  primary = false,
}) => (
  <Button
    onClick={onClick}
    variant={primary ? "primary" : "secondary"}
    size="lg"
    className="flex items-center gap-2"
    title={label}
  >
    <Icon className="w-4 h-4" />
    <span>{label}</span>
  </Button>
);

export const HistorySettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const osType = useOsType();
  const jobs = useTranscriptionJobsStore((state) => state.jobs);
  const reads = useFileReadsStore((state) => state.reads);
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [hasMore, setHasMore] = useState(true);
  const sentinelRef = useRef<HTMLDivElement>(null);
  const entriesRef = useRef<HistoryEntry[]>([]);
  const loadingRef = useRef(false);
  const [query, setQuery] = useState("");
  const [starred, setStarred] = useState(false);
  const [chosen, setChosen] = useState<number | null>(null);
  const [older, setOlder] = useState(false);
  const filtering = !!query.trim() || starred;

  // Keep ref in sync for use in IntersectionObserver callback
  useEffect(() => {
    entriesRef.current = entries;
  }, [entries]);

  const loadPage = useCallback(async (cursor?: number) => {
    const isFirstPage = cursor === undefined;
    if (!isFirstPage && loadingRef.current) return;
    loadingRef.current = true;

    if (isFirstPage) setLoading(true);

    try {
      const result = await commands.getHistoryEntries(
        cursor ?? null,
        PAGE_SIZE,
      );
      if (result.status === "ok") {
        const { entries: newEntries, has_more } = result.data;
        setEntries((prev) => {
          if (isFirstPage) return newEntries;
          const existingIds = new Set(prev.map((entry) => entry.id));
          return [
            ...prev,
            ...newEntries.filter((entry) => !existingIds.has(entry.id)),
          ];
        });
        setHasMore(has_more);
      }
    } catch (error) {
      console.error("Failed to load history entries:", error);
    } finally {
      setLoading(false);
      loadingRef.current = false;
    }
  }, []);

  // Initial load
  useEffect(() => {
    loadPage();
  }, [loadPage]);

  // Infinite scroll via IntersectionObserver
  useEffect(() => {
    if (loading) return;

    const sentinel = sentinelRef.current;
    if (!sentinel || !hasMore) return;

    const observer = new IntersectionObserver(
      (observerEntries) => {
        const first = observerEntries[0];
        if (first.isIntersecting) {
          const lastEntry = entriesRef.current[entriesRef.current.length - 1];
          if (lastEntry) {
            loadPage(lastEntry.id);
          }
        }
      },
      { threshold: 0 },
    );

    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [loading, hasMore, loadPage, older]);

  // A search looks through everything, not only what has been scrolled to.
  useEffect(() => {
    const last = entries[entries.length - 1];
    if (filtering && hasMore && !loading && last) loadPage(last.id);
  }, [filtering, hasMore, loading, entries, loadPage]);

  // Listen for new entries added from the transcription pipeline
  useEffect(() => {
    const unlisten = events.historyUpdatePayload.listen((event) => {
      const payload: HistoryUpdatePayload = event.payload;
      if (payload.action === "added") {
        setEntries((prev) => [
          payload.entry,
          ...prev.filter((entry) => entry.id !== payload.entry.id),
        ]);
      } else if (payload.action === "updated") {
        setEntries((prev) =>
          prev.map((e) => (e.id === payload.entry.id ? payload.entry : e)),
        );
      }
      // "deleted" and "toggled" are handled by optimistic updates only,
      // so we intentionally ignore them here to avoid double-mutation.
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const toggleSaved = async (id: number) => {
    // Optimistic update
    setEntries((prev) =>
      prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
    );
    try {
      const result = await commands.toggleHistoryEntrySaved(id);
      if (result.status !== "ok") {
        // Revert on failure
        setEntries((prev) =>
          prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
        );
      }
    } catch (error) {
      console.error("Failed to toggle saved status:", error);
      // Revert on failure
      setEntries((prev) =>
        prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
      );
    }
  };

  const getAudioUrl = useCallback(
    async (fileName: string) => {
      try {
        const result = await commands.getAudioFilePath(fileName);
        if (result.status === "ok") {
          if (osType === "linux") {
            const fileData = await readFile(result.data);
            const blob = new Blob([fileData], { type: "audio/wav" });
            return URL.createObjectURL(blob);
          }
          return convertFileSrc(result.data, "asset");
        }
        return null;
      } catch (error) {
        console.error("Failed to get audio file path:", error);
        return null;
      }
    },
    [osType],
  );

  const deleteAudioEntry = async (id: number) => {
    // Optimistically remove
    setEntries((prev) => prev.filter((e) => e.id !== id));
    try {
      const result = await commands.deleteHistoryEntry(id);
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to delete entry:", error);
      loadPage();
      throw error;
    }
  };

  const transcribeFile = async () => {
    try {
      await pickAndTranscribeFiles();
    } catch (error) {
      console.error("Failed to pick a file to transcribe:", error);
      notify({ title: t("settings.history.transcribeFailed") });
    }
  };

  const openRecordingsFolder = async () => {
    try {
      const result = await commands.openRecordingsFolder();
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to open recordings folder:", error);
    }
  };

  let content: React.ReactNode;

  if (loading) {
    content = (
      <div className="py-3 text-center text-ink-2">
        {t("settings.history.loading")}
      </div>
    );
  } else if (entries.length === 0 && reads.length === 0) {
    content = (
      <div className="py-3 text-center text-ink-2">
        {t("settings.history.empty")}
      </div>
    );
  } else {
    const wanted = query.trim().toLowerCase();
    const found = entries.filter(
      (entry) =>
        (!starred || entry.saved) &&
        `${entry.transcription_text} ${entry.post_processed_text ?? ""} ${entry.source_name ?? ""}`
          .toLowerCase()
          .includes(wanted),
    );
    const days = DAYS.map((day) => ({
      day,
      rows: found.filter((entry) => dayOf(Number(entry.timestamp)) === day),
    })).filter((group) => group.rows.length);
    // The newest one is open until another is pressed.
    const open = found.find((entry) => entry.id === chosen) ?? days[0]?.rows[0];
    const hasOlder = days.some((group) => group.day === TEXT.older);
    // Older ones are read in only when they are being looked at.
    const loadMore = older || filtering || !hasOlder;
    content = (
      <AudioPlayerGroup>
        {!filtering && reads.length > 0 && (
          <div className="divide-y divide-line">
            {reads.map((read) => (
              <FileReadRow key={`read-${read.id}`} read={read} />
            ))}
          </div>
        )}
        {!found.length && !hasMore && (
          <p className="py-5 text-ink-2">{TEXT.nothing}</p>
        )}
        <div className="flex flex-wrap items-start gap-[16px]">
          <div className="min-w-[220px] flex-1">
            {days.map((group) => {
              const folded = group.day === TEXT.older && !older && !filtering;
              return (
                <section key={group.day}>
                  <button
                    type="button"
                    aria-expanded={!folded}
                    disabled={group.day !== TEXT.older}
                    onClick={() => setOlder(!older)}
                    className={`w-full border-b border-line-strong pt-[8px] pb-[3px] text-start font-mono text-[11px] uppercase text-ink-2 ${
                      group.day === TEXT.older ? "cursor-pointer" : ""
                    }`}
                  >
                    {folded ? `› ${group.day}` : group.day}
                  </button>
                  {!folded &&
                    group.rows.map((entry) => (
                      <button
                        key={entry.id}
                        type="button"
                        aria-current={entry.id === open?.id}
                        onClick={() => setChosen(entry.id)}
                        className={`block w-full cursor-pointer border-b border-line px-[10px] py-[8px] text-start ${
                          entry.id === open?.id
                            ? "bg-surface shadow-[inset_3px_0_0_var(--color-text)]"
                            : ""
                        }`}
                      >
                        <span className="block truncate">
                          {typedOf(entry) || entry.source_name || "…"}
                        </span>
                        <span className="block truncate text-[12px] text-ink-2">
                          {entry.saved ? "★ " : ""}
                          {formatDateTime(
                            String(entry.timestamp),
                            i18n.language,
                          )}
                        </span>
                      </button>
                    ))}
                </section>
              );
            })}
            {loadMore && <div ref={sentinelRef} className="h-1" />}
          </div>
          {open && (
            <div className="sticky top-0 min-w-[260px] flex-[1.15]">
              <HistoryDetail
                key={open.id}
                entry={open}
                job={jobs[open.id]}
                onToggleSaved={() => toggleSaved(open.id)}
                onCopyText={() => copyToClipboard(typedOf(open))}
                getAudioUrl={getAudioUrl}
                deleteAudio={deleteAudioEntry}
                retryTranscription={commands.retryHistoryEntryTranscription}
                cancelTranscription={commands.cancelHistoryEntryTranscription}
              />
            </div>
          )}
        </div>
      </AudioPlayerGroup>
    );
  }

  return (
    <Page
      title={t("settings.history.title")}
      sub={TEXT.intro}
      end={
        <>
          <HeaderButton
            onClick={transcribeFile}
            label={t("settings.history.transcribeFile")}
            icon={FilePlus}
            primary
          />
          <HeaderButton
            onClick={openRecordingsFolder}
            label={t("settings.history.openFolder")}
            icon={FolderOpen}
          />
        </>
      }
    >
      <div className="flex flex-wrap items-center gap-2">
        <Input
          type="search"
          className="min-w-[220px] flex-1"
          aria-label={TEXT.search}
          placeholder={TEXT.search}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <Button
          size="sm"
          variant={starred ? "primary" : "secondary"}
          aria-pressed={starred}
          onClick={() => setStarred(!starred)}
        >
          {TEXT.starred}
        </Button>
      </div>
      <div className="mt-[8px]">{content}</div>
      <div className="mt-[20px]">
        <SettingsGroup title={TEXT.keeping}>
          <HistoryLimit descriptionMode="tooltip" grouped={true} />
          <CountWords />
          <ClearHistory />
          <RecordingRetentionPeriodSelector
            descriptionMode="tooltip"
            grouped={true}
          />
        </SettingsGroup>
      </div>
    </Page>
  );
};

interface HistoryEntryProps {
  entry: HistoryEntry;
  job?: ActiveJobStatus;
  onToggleSaved: () => void;
  onCopyText: () => Promise<boolean>;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
  retryTranscription: (id: number) => Promise<void>;
  cancelTranscription: (id: number) => Promise<void>;
}

const HistoryDetail: React.FC<HistoryEntryProps> = ({
  entry,
  job,
  onToggleSaved,
  onCopyText,
  getAudioUrl,
  deleteAudio,
  retryTranscription,
  cancelTranscription,
}) => {
  const { t, i18n } = useTranslation();
  const [showCopied, setShowCopied] = useState(false);
  // Pressed cancel: a running job stops after its current chunk.
  const [cancelling, setCancelling] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [showHeard, setShowHeard] = useState(false);

  // Queued or being transcribed in the background.
  const retrying = job !== undefined;
  useEffect(() => {
    if (!retrying) setCancelling(false);
  }, [retrying]);
  const typed = typedOf(entry);
  const hasTranscription = typed.length > 0;
  const long = typed.length > SHORT;

  const handleLoadAudio = useCallback(
    () => getAudioUrl(entry.file_name),
    [getAudioUrl, entry.file_name],
  );

  const handleCopyText = async () => {
    if (!hasTranscription) {
      return;
    }

    const copied = await onCopyText();
    if (!copied) {
      notify({ title: t("settings.history.copyError") });
      return;
    }

    setShowCopied(true);
    setTimeout(() => setShowCopied(false), 2000);
  };

  const handleDeleteEntry = async () => {
    try {
      await deleteAudio(entry.id);
    } catch (error) {
      console.error("Failed to delete entry:", error);
      notify({ title: t("settings.history.deleteError") });
    }
  };

  const formattedDate = formatDateTime(String(entry.timestamp), i18n.language);

  let progressText = t("settings.history.transcribing");
  if (job?.state === "queued") {
    progressText = t("settings.history.waiting");
  } else if (job?.state === "running" && job.percent > 0) {
    progressText = t("settings.history.transcribingPercent", {
      percent: job.percent,
    });
  }

  return (
    <div className="flex flex-col gap-[10px] border border-line bg-surface p-[14px]">
      <div className="flex justify-between gap-3 font-mono text-[11px] uppercase text-ink-2">
        <span>{TEXT.typed}</span>
        <span className="truncate normal-case">
          {entry.source_name ?? formattedDate}
        </span>
      </div>
      <p
        className={`m-0 whitespace-pre-wrap break-words font-display text-base leading-6 ${
          hasTranscription && !retrying ? "cursor-text select-text" : ""
        }`}
        style={retrying ? TRANSCRIBE_PULSE : undefined}
      >
        {retrying && <TranscribePulseKeyframes />}
        {retrying
          ? progressText
          : hasTranscription
            ? long && !expanded
              ? `${typed.slice(0, SHORT).trimEnd()}…`
              : typed
            : entry.source_name
              ? // Cancelled, interrupted by a quit, or failed.
                t("settings.history.notTranscribed")
              : t("settings.history.transcriptionFailed")}
      </p>
      {long && !retrying && (
        <button
          type="button"
          onClick={() => setExpanded(!expanded)}
          className="cursor-pointer self-start text-[12.5px] underline"
        >
          {expanded ? TEXT.showLess : TEXT.showAll(typed.split(/\s+/).length)}
        </button>
      )}
      {entry.post_processed_text && !retrying && (
        <>
          <button
            type="button"
            aria-expanded={showHeard}
            onClick={() => setShowHeard(!showHeard)}
            className="cursor-pointer self-start text-[12.5px] text-ink-2"
          >
            {showHeard ? "⌄" : "›"} {TEXT.heard}
          </button>
          {showHeard && (
            <p className="m-0 max-h-[180px] select-text overflow-y-auto text-[13px] text-ink-2">
              {entry.transcription_text}
            </p>
          )}
        </>
      )}

      <AudioPlayer onLoadRequest={handleLoadAudio} className="w-full" />
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          size="sm"
          variant="secondary"
          onClick={handleCopyText}
          disabled={!hasTranscription || retrying}
          title={t("settings.history.copyToClipboard")}
        >
          {showCopied ? TEXT.copied : TEXT.copy}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          aria-pressed={entry.saved}
          onClick={onToggleSaved}
          title={
            entry.saved
              ? t("settings.history.unsave")
              : t("settings.history.save")
          }
        >
          <Star
            width={14}
            height={14}
            fill={entry.saved ? "currentColor" : "none"}
          />
          {TEXT.star}
        </Button>
        {retrying ? (
          <Button
            size="sm"
            variant="secondary"
            onClick={() => {
              setCancelling(true);
              void cancelTranscription(entry.id);
            }}
            disabled={cancelling}
            title={t("settings.history.cancelTranscription")}
          >
            {TEXT.stop}
          </Button>
        ) : (
          <Button
            size="sm"
            variant="secondary"
            onClick={() => retryTranscription(entry.id)}
            title={t("settings.history.retranscribe")}
          >
            {TEXT.again}
          </Button>
        )}
        <Button
          size="sm"
          variant="danger"
          onClick={handleDeleteEntry}
          title={t("settings.history.delete")}
        >
          {TEXT.erase}
        </Button>
      </div>
    </div>
  );
};
