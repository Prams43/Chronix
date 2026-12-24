import React, { useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  Film,
  FolderOpen,
  Scissors,
  Send,
  Smartphone,
  Trash2,
  RefreshCw,
  Loader2,
  Clock,
} from "lucide-react";
import { ClipItem, formatBytes, formatDuration } from "../types";

interface Props {
  clips: ClipItem[];
  onRefresh: () => void;
  onOpenFolder: () => void;
  onDelete: (path: string) => Promise<void>;
  onTrim: (path: string, start: number, end: number) => Promise<void>;
  onCompressDiscord: (path: string, start?: number, end?: number) => Promise<void>;
  onExportVertical: (path: string, start?: number, end?: number) => Promise<void>;
  onGoHome: () => void;
}

const VIDEO_POSTER =
  "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='1280' height='720'><rect width='100%25' height='100%25' fill='%230c0b0a'/></svg>";

export const ClipsView: React.FC<Props> = ({
  clips,
  onRefresh,
  onOpenFolder,
  onDelete,
  onTrim,
  onCompressDiscord,
  onExportVertical,
  onGoHome,
}) => {
  const [selected, setSelected] = useState<ClipItem | null>(null);
  const [trimStart, setTrimStart] = useState<number>(0);
  const [trimEnd, setTrimEnd] = useState<number>(0);
  const [videoDuration, setVideoDuration] = useState<number>(0);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);

  useEffect(() => {
    if (!selected && clips.length > 0) {
      setSelected(clips[0]);
    } else if (selected && !clips.some((c) => c.path === selected.path)) {
      setSelected(clips[0] ?? null);
    }
  }, [clips, selected]);

  useEffect(() => {
    setTrimStart(0);
    setTrimEnd(selected?.durationSeconds ?? 0);
    setVideoDuration(selected?.durationSeconds ?? 0);
  }, [selected?.path]);

  const handleLoadedMetadata = () => {
    const dur = videoRef.current?.duration ?? 0;
    if (Number.isFinite(dur) && dur > 0) {
      setVideoDuration(dur);
      setTrimStart(0);
      setTrimEnd(dur);
    }
  };

  const runAction = async (label: string, fn: () => Promise<void>) => {
    setBusyAction(label);
    try {
      await fn();
    } finally {
      setBusyAction(null);
    }
  };

  const hasCustomRange =
    videoDuration > 0 && (trimStart > 0.2 || trimEnd < videoDuration - 0.2);

  return (
    <div className="mx-auto flex h-full min-h-0 w-full max-w-[1280px] flex-col overflow-hidden">
      {/* Compact Header Strip */}
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-4 border-b border-hair-strong px-7 py-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-ink">
            <span>Clips Library </span>
            <span className="font-normal tabular-nums text-slate">({clips.length})</span>
          </h1>
          <p className="mt-0.5 text-sm text-slate">
            Review clips, trim losslessly without re-encoding, compress under 10 MB for Discord, or export 9:16 vertical.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onRefresh}
            className="deck-action deck-action-sm"
          >
            <RefreshCw className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>Refresh</span>
          </button>
          <button
            type="button"
            onClick={onOpenFolder}
            className="deck-action deck-action-sm"
          >
            <FolderOpen
              className="h-3.5 w-3.5 shrink-0 text-signal-hi"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            <span>Open Folder</span>
          </button>
        </div>
      </div>

      {clips.length === 0 ? (
        <div className="deck-well flex flex-1 flex-col items-center justify-center p-12 text-center">
          <Film className="h-10 w-10 text-muted" strokeWidth={1.5} aria-hidden="true" />
          <h2 className="mt-4 text-lg font-semibold text-ink">No clips saved yet</h2>
          <p className="mt-1.5 max-w-[44ch] text-sm text-slate">
            Instant replays saved via hotkey and automatic VALORANT highlight reels will appear here immediately.
          </p>
          <button
            type="button"
            onClick={onGoHome}
            className="deck-btn-primary mt-6 whitespace-nowrap"
          >
            <span>Go to Home</span>
          </button>
        </div>
      ) : (
        <div className="grid min-h-0 flex-1 grid-cols-12 overflow-hidden">
          {/* Left 4 cols: Self-scrolling Clip Index Rail */}
          <div className="deck-well col-span-4 flex min-h-0 flex-col overflow-hidden border-r border-hair">
            <div className="flex shrink-0 items-center justify-between border-b border-hair px-5 py-3 text-xs text-slate">
              <span className="font-medium text-ink">Saved Videos</span>
              <span className="tabular-nums">{clips.length} files</span>
            </div>

            <div className="min-h-0 flex-1 divide-y divide-hair overflow-y-auto">
              {clips.map((clip) => {
                const isSelected = selected?.path === clip.path;
                const dateStr = new Date(clip.modifiedEpochMs).toLocaleString("en-US", {
                  month: "short",
                  day: "2-digit",
                  hour: "2-digit",
                  minute: "2-digit",
                });
                return (
                  <button
                    key={clip.path}
                    type="button"
                    onClick={() => setSelected(clip)}
                    aria-current={isSelected ? "true" : undefined}
                    className={`flex w-full cursor-pointer flex-col gap-1.5 border-l-2 px-5 py-3.5 text-left transition-colors duration-100 ${
                      isSelected
                        ? "border-l-signal bg-surface"
                        : "border-l-transparent hover:bg-surface/60"
                    }`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="rounded-sm bg-paper px-1.5 py-0.5 text-xs font-medium text-signal-hi">
                        {clip.gameTag}
                      </span>
                      <span className="text-xs tabular-nums text-slate">
                        {formatBytes(clip.sizeBytes)}
                      </span>
                    </div>
                    <p className="truncate text-xs font-medium text-ink">{clip.filename}</p>
                    <div className="flex items-center justify-between text-xs text-slate">
                      <span>{dateStr}</span>
                      <span className="inline-flex items-center gap-1 tabular-nums">
                        <Clock className="h-3 w-3 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                        {formatDuration(clip.durationSeconds)}
                      </span>
                    </div>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Right 8 cols: Strictly Bounded Video Monitor + Pinned Trim & Export Dock */}
          <div className="col-span-8 flex min-h-0 flex-col overflow-hidden">
            {selected && (
              <>
                {/* Top Clip Title Bar */}
                <div className="flex shrink-0 items-center justify-between gap-4 border-b border-hair px-6 py-2.5 text-xs">
                  <span className="truncate font-medium text-ink">{selected.filename}</span>
                  <span className="shrink-0 tabular-nums text-slate">
                    {formatBytes(selected.sizeBytes)}
                  </span>
                </div>

                {/* Bounded Video Stage (never overflows or pushes trim below viewport!) */}
                <div className="relative flex min-h-0 flex-1 items-center justify-center overflow-hidden bg-well p-3">
                  <video
                    ref={videoRef}
                    key={selected.path}
                    src={convertFileSrc(selected.path)}
                    poster={VIDEO_POSTER}
                    controls
                    onLoadedMetadata={handleLoadedMetadata}
                    className="h-full max-h-full w-full max-w-full object-contain"
                  />
                </div>

                {/* Pinned Trim Fader Dock */}
                <div className="shrink-0 border-t border-hair bg-paper px-6 py-3.5">
                  <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2 text-xs">
                    <span className="font-medium text-ink">Trim range</span>
                    <div className="flex items-baseline gap-2 font-mono tabular-nums text-signal-hi">
                      <span>{formatDuration(trimStart)}</span>
                      <span className="font-sans text-slate">to</span>
                      <span>{formatDuration(trimEnd)}</span>
                      <span className="font-sans text-slate">
                        ({formatDuration(Math.max(0, trimEnd - trimStart))})
                      </span>
                    </div>
                  </div>

                  <div className="grid grid-cols-2 gap-6">
                    <div>
                      <div className="mb-1.5 flex items-center justify-between text-xs text-slate">
                        <label htmlFor="trim-in">Start (In)</label>
                        <button
                          type="button"
                          onClick={() => {
                            const t = videoRef.current?.currentTime ?? 0;
                            setTrimStart(Math.min(t, Math.max(0, trimEnd - 0.5)));
                          }}
                          className="cursor-pointer whitespace-nowrap text-signal-hi transition-colors duration-100 hover:text-ink"
                        >
                          Use playhead
                        </button>
                      </div>
                      <input
                        id="trim-in"
                        type="range"
                        min={0}
                        max={Math.max(videoDuration, 1)}
                        step={0.1}
                        value={trimStart}
                        onChange={(e) => {
                          const v = parseFloat(e.target.value);
                          setTrimStart(Math.min(v, Math.max(0, trimEnd - 0.5)));
                          if (videoRef.current) videoRef.current.currentTime = v;
                        }}
                        className="deck-fader"
                      />
                    </div>

                    <div>
                      <div className="mb-1.5 flex items-center justify-between text-xs text-slate">
                        <label htmlFor="trim-out">End (Out)</label>
                        <button
                          type="button"
                          onClick={() => {
                            const t = videoRef.current?.currentTime ?? videoDuration;
                            setTrimEnd(Math.max(t, trimStart + 0.5));
                          }}
                          className="cursor-pointer whitespace-nowrap text-signal-hi transition-colors duration-100 hover:text-ink"
                        >
                          Use playhead
                        </button>
                      </div>
                      <input
                        id="trim-out"
                        type="range"
                        min={0}
                        max={Math.max(videoDuration, 1)}
                        step={0.1}
                        value={trimEnd}
                        onChange={(e) => {
                          const v = parseFloat(e.target.value);
                          setTrimEnd(Math.max(v, trimStart + 0.5));
                          if (videoRef.current) videoRef.current.currentTime = v;
                        }}
                        className="deck-fader"
                      />
                    </div>
                  </div>
                </div>

                {/* Pinned Export Transport Bar */}
                <div className="flex shrink-0 flex-wrap items-center justify-between gap-2.5 border-t border-hair bg-well px-6 py-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      disabled={!!busyAction || trimEnd - trimStart < 0.5}
                      onClick={() =>
                        runAction("trim", () => onTrim(selected.path, trimStart, trimEnd))
                      }
                      className="deck-btn-primary deck-action-sm"
                    >
                      {busyAction === "trim" ? (
                        <Loader2
                          className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                          strokeWidth={1.75}
                          aria-hidden="true"
                        />
                      ) : (
                        <Scissors className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                      )}
                      <span>Lossless Trim</span>
                    </button>

                    <button
                      type="button"
                      disabled={!!busyAction}
                      onClick={() =>
                        runAction("discord", () =>
                          onCompressDiscord(
                            selected.path,
                            hasCustomRange ? trimStart : undefined,
                            hasCustomRange ? trimEnd : undefined
                          )
                        )
                      }
                      className="deck-action deck-action-sm"
                    >
                      {busyAction === "discord" ? (
                        <Loader2
                          className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                          strokeWidth={1.75}
                          aria-hidden="true"
                        />
                      ) : (
                        <Send className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                      )}
                      <span>Discord (&lt;10 MB)</span>
                    </button>

                    <button
                      type="button"
                      disabled={!!busyAction}
                      onClick={() =>
                        runAction("vertical", () =>
                          onExportVertical(
                            selected.path,
                            hasCustomRange ? trimStart : undefined,
                            hasCustomRange ? trimEnd : undefined
                          )
                        )
                      }
                      className="deck-action deck-action-sm"
                    >
                      {busyAction === "vertical" ? (
                        <Loader2
                          className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                          strokeWidth={1.75}
                          aria-hidden="true"
                        />
                      ) : (
                        <Smartphone
                          className="h-3.5 w-3.5 shrink-0"
                          strokeWidth={1.75}
                          aria-hidden="true"
                        />
                      )}
                      <span>Export 9:16</span>
                    </button>
                  </div>

                  <button
                    type="button"
                    disabled={!!busyAction}
                    onClick={() => runAction("delete", () => onDelete(selected.path))}
                    className="deck-action deck-action-danger deck-action-sm"
                  >
                    <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>Delete</span>
                  </button>
                </div>
              </>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
