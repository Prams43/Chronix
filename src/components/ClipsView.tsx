import React, { useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  Film,
  FolderOpen,
  FolderSearch,
  Scissors,
  Send,
  Smartphone,
  Trash2,
  RefreshCw,
  Loader2,
  Clock,
  X,
} from "lucide-react";
import { ClipItem, formatBytes, formatDuration } from "../types";

interface Props {
  clips: ClipItem[];
  outputDir: string;
  permanentDelete: boolean;
  onTogglePermanentDelete: (permanent: boolean) => void;
  onRefresh: () => void;
  onOpenFolder: () => void;
  onChangeFolder: () => Promise<void>;
  onDelete: (path: string) => Promise<void>;
  onDeleteMany: (paths: string[]) => Promise<void>;
  onTrim: (path: string, start: number, end: number) => Promise<void>;
  onCompressDiscord: (path: string, start?: number, end?: number) => Promise<void>;
  onExportVertical: (path: string, start?: number, end?: number) => Promise<void>;
  onGoHome: () => void;
}

const VIDEO_POSTER =
  "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='1280' height='720'><rect width='100%25' height='100%25' fill='%23101114'/></svg>";

export const ClipsView: React.FC<Props> = ({
  clips,
  outputDir,
  permanentDelete,
  onTogglePermanentDelete,
  onRefresh,
  onOpenFolder,
  onChangeFolder,
  onDelete,
  onDeleteMany,
  onTrim,
  onCompressDiscord,
  onExportVertical,
  onGoHome,
}) => {
  const [selected, setSelected] = useState<ClipItem | null>(null);
  const [checkedPaths, setCheckedPaths] = useState<Set<string>>(() => new Set());
  const [lastAnchorIdx, setLastAnchorIdx] = useState<number | null>(null);
  const [confirmMode, setConfirmMode] = useState<"none" | "selected" | "all">("none");
  const [trimStart, setTrimStart] = useState<number>(0);
  const [trimEnd, setTrimEnd] = useState<number>(0);
  const [videoDuration, setVideoDuration] = useState<number>(0);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const selectAllRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const validPaths = new Set(clips.map((c) => c.path));
    setCheckedPaths((prev) => {
      let changed = false;
      const next = new Set<string>();
      prev.forEach((p) => {
        if (validPaths.has(p)) next.add(p);
        else changed = true;
      });
      return changed ? next : prev;
    });

    if (!selected && clips.length > 0) {
      setSelected(clips[0]);
    } else if (selected && !validPaths.has(selected.path)) {
      setSelected(clips[0] ?? null);
    }
  }, [clips, selected]);

  useEffect(() => {
    setTrimStart(0);
    setTrimEnd(selected?.durationSeconds ?? 0);
    setVideoDuration(selected?.durationSeconds ?? 0);
  }, [selected?.path]);

  const checkedCount = checkedPaths.size;
  const allChecked = clips.length > 0 && checkedCount === clips.length;
  const someChecked = checkedCount > 0 && checkedCount < clips.length;

  useEffect(() => {
    if (selectAllRef.current) {
      selectAllRef.current.indeterminate = someChecked;
    }
  }, [someChecked]);

  useEffect(() => {
    if (confirmMode === "selected" && checkedCount === 0) {
      setConfirmMode("none");
    }
    if (clips.length === 0 && confirmMode !== "none") {
      setConfirmMode("none");
    }
  }, [checkedCount, clips.length, confirmMode]);

  const checkedSizeBytes = useMemo(() => {
    if (checkedCount === 0) return 0;
    let total = 0;
    for (const c of clips) {
      if (checkedPaths.has(c.path)) total += c.sizeBytes;
    }
    return total;
  }, [clips, checkedPaths, checkedCount]);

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

  const toggleCheck = (clip: ClipItem, idx: number, shiftKey: boolean) => {
    setConfirmMode("none");
    setCheckedPaths((prev) => {
      const next = new Set(prev);
      const willCheck = !next.has(clip.path);

      if (shiftKey && lastAnchorIdx !== null && lastAnchorIdx < clips.length) {
        const lo = Math.min(lastAnchorIdx, idx);
        const hi = Math.max(lastAnchorIdx, idx);
        for (let i = lo; i <= hi; i++) {
          if (willCheck) next.add(clips[i].path);
          else next.delete(clips[i].path);
        }
      } else {
        if (willCheck) next.add(clip.path);
        else next.delete(clip.path);
      }
      return next;
    });
    setLastAnchorIdx(idx);
  };

  const toggleSelectAll = () => {
    setConfirmMode("none");
    if (allChecked) {
      setCheckedPaths(new Set());
    } else {
      setCheckedPaths(new Set(clips.map((c) => c.path)));
    }
  };

  const executeDeleteSelected = async () => {
    const paths = Array.from(checkedPaths);
    if (paths.length === 0) return;
    setConfirmMode("none");
    await runAction("delete-many", async () => {
      await onDeleteMany(paths);
      setCheckedPaths(new Set());
    });
  };

  const executeDeleteAll = async () => {
    const paths = clips.map((c) => c.path);
    if (paths.length === 0) return;
    setConfirmMode("none");
    await runAction("delete-all", async () => {
      await onDeleteMany(paths);
      setCheckedPaths(new Set());
    });
  };

  const hasCustomRange =
    videoDuration > 0 && (trimStart > 0.2 || trimEnd < videoDuration - 0.2);

  return (
    <div className="mx-auto flex h-full min-h-0 w-full max-w-[1160px] flex-col overflow-hidden px-7 py-5">
      {/* Flat Header Row */}
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-4 border-b border-rule pb-4">
        <div className="min-w-0">
          <h1 className="text-2xl text-ink">
            <span>Clips </span>
            <span className="c-num text-lg font-normal text-muted">({clips.length})</span>
          </h1>
          <p
            className="mt-0.5 max-w-[440px] truncate text-xs text-muted"
            title={outputDir || "Videos\\Chronix"}
          >
            Folder: <span className="text-ink-2">{outputDir || "Videos\\Chronix"}</span>
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <label
            className="flex cursor-pointer items-center gap-2 text-xs"
            title={
              permanentDelete
                ? "Permanent delete is ON: deleted clips cannot be recovered"
                : "Permanent delete is OFF: deleted clips move safely to Windows Recycle Bin"
            }
          >
            <span className={permanentDelete ? "font-semibold text-danger" : "text-ink-2"}>
              {permanentDelete ? "Permanent delete" : "Recycle Bin"}
            </span>
            <input
              type="checkbox"
              checked={permanentDelete}
              onChange={(e) => onTogglePermanentDelete(e.target.checked)}
              className="c-switch"
              aria-label="Toggle permanent delete instead of moving clips to Recycle Bin"
            />
          </label>

          <button type="button" onClick={onRefresh} className="c-btn-sec c-btn-sm">
            <RefreshCw className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>Refresh</span>
          </button>

          <button
            type="button"
            disabled={!!busyAction}
            onClick={() => void runAction("change-folder", onChangeFolder)}
            className="c-btn-sec c-btn-sm"
            title="Choose a custom folder to save and browse clips"
          >
            <FolderSearch className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>Change folder</span>
          </button>

          <button type="button" onClick={onOpenFolder} className="c-btn-sec c-btn-sm">
            <FolderOpen className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>Open folder</span>
          </button>

          {clips.length > 0 &&
            (confirmMode === "all" ? (
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  disabled={!!busyAction}
                  onClick={() => void executeDeleteAll()}
                  className="c-btn c-btn-sm"
                >
                  {busyAction === "delete-all" ? (
                    <Loader2
                      className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                      strokeWidth={1.75}
                      aria-hidden="true"
                    />
                  ) : (
                    <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  )}
                  <span>
                    {permanentDelete
                      ? `Confirm permanent delete (${clips.length})`
                      : `Confirm recycle all (${clips.length})`}
                  </span>
                </button>
                <button
                  type="button"
                  onClick={() => setConfirmMode("none")}
                  className="c-btn-sec c-btn-sm"
                  aria-label="Cancel delete all"
                >
                  <X className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>Cancel</span>
                </button>
              </div>
            ) : (
              <button
                type="button"
                disabled={!!busyAction}
                onClick={() => setConfirmMode("all")}
                className="c-btn-danger c-btn-sm"
              >
                <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                <span>{permanentDelete ? "Delete all" : "Recycle all"}</span>
              </button>
            ))}
        </div>
      </div>

      {clips.length === 0 ? (
        <div className="flex flex-1 flex-col items-center justify-center p-12 text-center">
          <Film className="h-9 w-9 text-muted" strokeWidth={1.5} aria-hidden="true" />
          <h2 className="mt-4 text-lg text-ink">No clips saved yet</h2>
          <p className="mt-1.5 max-w-[42ch] text-sm text-muted">
            Instant replays saved via hotkey and automatic VALORANT highlight reels appear here right away.
          </p>
          <div className="mt-5 flex items-center gap-2.5">
            <button type="button" onClick={onGoHome} className="c-btn">
              <span>Go to Home</span>
            </button>
            <button
              type="button"
              disabled={!!busyAction}
              onClick={() => void runAction("change-folder", onChangeFolder)}
              className="c-btn-sec"
            >
              <FolderSearch className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
              <span>Choose folder</span>
            </button>
          </div>
        </div>
      ) : (
        <div className="grid min-h-0 flex-1 grid-cols-12 gap-6 overflow-hidden pt-4">
          {/* Left 4 cols: Flat Clip Index with Multi-Select */}
          <div className="col-span-4 flex min-h-0 flex-col overflow-hidden border-r border-rule pr-4">
            <div className="flex shrink-0 items-center justify-between gap-2 border-b border-rule px-4 py-3 text-xs">
              <label className="flex cursor-pointer items-center gap-2.5 text-ink-2">
                <input
                  ref={selectAllRef}
                  type="checkbox"
                  checked={allChecked}
                  onChange={toggleSelectAll}
                  className="c-check"
                  aria-label="Select all clips"
                />
                <span className="font-medium">
                  {checkedCount > 0 ? `${checkedCount} selected` : "Select all"}
                </span>
              </label>

              <span className="c-num text-muted">
                {checkedCount > 0 ? formatBytes(checkedSizeBytes) : `${clips.length} files`}
              </span>
            </div>

            {checkedCount > 0 && (
              <div className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-rule bg-paper px-3 py-2">
                {confirmMode === "selected" ? (
                  <>
                    <button
                      type="button"
                      disabled={!!busyAction}
                      onClick={() => void executeDeleteSelected()}
                      className="c-btn c-btn-sm"
                    >
                      {busyAction === "delete-many" ? (
                        <Loader2
                          className="h-3.5 w-3.5 shrink-0 motion-safe:animate-spin"
                          strokeWidth={1.75}
                          aria-hidden="true"
                        />
                      ) : (
                        <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                      )}
                      <span>Confirm ({checkedCount})</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => setConfirmMode("none")}
                      className="c-btn-sec c-btn-sm"
                    >
                      Cancel
                    </button>
                  </>
                ) : (
                  <>
                    <button
                      type="button"
                      disabled={!!busyAction}
                      onClick={() => setConfirmMode("selected")}
                      className="c-btn-danger c-btn-sm"
                    >
                      <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                      <span>
                        {permanentDelete
                          ? `Delete permanently (${checkedCount})`
                          : `Move to Recycle Bin (${checkedCount})`}
                      </span>
                    </button>
                    <button
                      type="button"
                      onClick={() => setCheckedPaths(new Set())}
                      className="cursor-pointer px-1.5 text-xs text-muted hover:text-ink"
                    >
                      Clear
                    </button>
                  </>
                )}
              </div>
            )}

            <div className="c-thin-scroll min-h-0 flex-1 divide-y divide-rule overflow-y-auto">
              {clips.map((clip, idx) => {
                const isSelected = selected?.path === clip.path;
                const isChecked = checkedPaths.has(clip.path);
                const dateStr = new Date(clip.modifiedEpochMs).toLocaleString("en-US", {
                  month: "short",
                  day: "2-digit",
                  hour: "2-digit",
                  minute: "2-digit",
                });
                return (
                  <div
                    key={clip.path}
                    className={`flex items-start gap-2.5 border-l-2 px-3.5 py-2.5 transition-colors duration-100 ${
                      isSelected
                        ? "border-l-crimson bg-paper-3"
                        : isChecked
                          ? "border-l-accent-edge bg-paper"
                          : "border-l-transparent hover:bg-paper-3/60"
                    }`}
                  >
                    <input
                      type="checkbox"
                      checked={isChecked}
                      onChange={() => {}}
                      onClick={(e) => {
                        e.stopPropagation();
                        toggleCheck(clip, idx, e.shiftKey);
                      }}
                      className="c-check mt-0.5"
                      aria-label={`Select ${clip.filename}`}
                    />

                    <button
                      type="button"
                      onClick={() => setSelected(clip)}
                      aria-current={isSelected ? "true" : undefined}
                      className="flex min-w-0 flex-1 cursor-pointer flex-col gap-1 text-left"
                    >
                      <div className="flex items-center justify-between gap-2 text-xs">
                        <span className={isSelected ? "font-semibold text-accent" : "text-ink-2"}>
                          {clip.gameTag}
                        </span>
                        <span className="c-num text-muted">{formatBytes(clip.sizeBytes)}</span>
                      </div>
                      <p className="truncate text-xs font-medium text-ink">{clip.filename}</p>
                      <div className="flex items-center justify-between text-xs text-muted">
                        <span>{dateStr}</span>
                        <span className="c-num inline-flex items-center gap-1">
                          <Clock className="h-3 w-3 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                          {formatDuration(clip.durationSeconds)}
                        </span>
                      </div>
                    </button>
                  </div>
                );
              })}
            </div>
          </div>

          {/* Right 8 cols: Bounded Video Player + Pinned Trim & Export Dock */}
          <div className="col-span-8 flex min-h-0 flex-col overflow-hidden">
            {selected && (
              <>
                <div className="flex shrink-0 items-baseline justify-between gap-4 border-b border-rule px-5 py-2.5 text-xs">
                  <span className="truncate font-medium text-ink">{selected.filename}</span>
                  <span className="c-num shrink-0 text-muted">
                    {formatBytes(selected.sizeBytes)}
                  </span>
                </div>

                <div className="relative flex min-h-0 flex-1 items-center justify-center overflow-hidden bg-paper p-2">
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

                {/* Pinned Trim Controls */}
                <div className="shrink-0 border-t border-rule px-5 py-3">
                  <div className="mb-2 flex flex-wrap items-baseline justify-between gap-2 text-xs">
                    <span className="font-medium text-ink">Trim range</span>
                    <span className="c-num font-semibold text-accent">
                      {formatDuration(trimStart)} to {formatDuration(trimEnd)} (
                      {formatDuration(Math.max(0, trimEnd - trimStart))})
                    </span>
                  </div>

                  <div className="grid grid-cols-2 gap-6">
                    <div>
                      <div className="mb-1.5 flex items-center justify-between text-xs text-muted">
                        <label htmlFor="trim-in">Start</label>
                        <button
                          type="button"
                          onClick={() => {
                            const t = videoRef.current?.currentTime ?? 0;
                            setTrimStart(Math.min(t, Math.max(0, trimEnd - 0.5)));
                          }}
                          className="cursor-pointer font-medium text-accent hover:text-accent-hi"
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
                        className="c-slider"
                      />
                    </div>

                    <div>
                      <div className="mb-1.5 flex items-center justify-between text-xs text-muted">
                        <label htmlFor="trim-out">End</label>
                        <button
                          type="button"
                          onClick={() => {
                            const t = videoRef.current?.currentTime ?? videoDuration;
                            setTrimEnd(Math.max(t, trimStart + 0.5));
                          }}
                          className="cursor-pointer font-medium text-accent hover:text-accent-hi"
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
                        className="c-slider"
                      />
                    </div>
                  </div>
                </div>

                {/* Pinned Export Bar */}
                <div className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-t border-rule bg-paper px-5 py-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      disabled={!!busyAction || trimEnd - trimStart < 0.5}
                      onClick={() =>
                        runAction("trim", () => onTrim(selected.path, trimStart, trimEnd))
                      }
                      className="c-btn c-btn-sm"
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
                      <span>Lossless trim</span>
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
                      className="c-btn-sec c-btn-sm"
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
                      className="c-btn-sec c-btn-sm"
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
                    className="c-btn-danger c-btn-sm"
                  >
                    <Trash2 className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                    <span>{permanentDelete ? "Delete permanently" : "Move to Recycle Bin"}</span>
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
