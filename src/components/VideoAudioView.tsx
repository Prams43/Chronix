import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderOpen, FolderSearch, Save } from "lucide-react";
import {
  AppSettings,
  CaptureMethod,
  DisplayInfo,
  EncoderProbeResult,
  EncoderPreference,
  VideoCodec,
  estimateRamMb,
  formatDuration,
} from "../types";

interface Props {
  settings: AppSettings;
  probe: EncoderProbeResult | null;
  onSave: (updated: AppSettings) => Promise<void>;
  onOpenFolder: (dir: string) => void;
}

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const RES_OPTIONS = [
  { value: 720, label: "720p" },
  { value: 1080, label: "1080p" },
  { value: 1440, label: "2K 1440p" },
  { value: 0, label: "Native" },
];

const FPS_OPTIONS = [30, 60, 90];

export const VideoAudioView: React.FC<Props> = ({ settings, probe, onSave, onOpenFolder }) => {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);
  const [saving, setSaving] = useState(false);
  const [browsing, setBrowsing] = useState(false);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setDisplays([
        {
          id: "\\\\.\\DISPLAY1",
          label: "DISPLAY1 [Primary] (1920x1080 - GPU)",
          adapterName: "GPU",
          width: 1920,
          height: 1080,
          left: 0,
          top: 0,
          isPrimary: true,
        },
      ]);
      return;
    }
    invoke<DisplayInfo[]>("list_displays")
      .then((list) => setDisplays(list))
      .catch(() => { });
  }, []);

  const isDirty =
    draft.lookbackSeconds !== settings.lookbackSeconds ||
    draft.scaleHeight !== settings.scaleHeight ||
    draft.fps !== settings.fps ||
    draft.bitrateMbps !== settings.bitrateMbps ||
    draft.stretchTo169 !== settings.stretchTo169 ||
    draft.captureMethod !== settings.captureMethod ||
    draft.captureDisplay !== settings.captureDisplay ||
    draft.captureSystemAudio !== settings.captureSystemAudio ||
    draft.captureMic !== settings.captureMic ||
    draft.systemVolume !== settings.systemVolume ||
    draft.micVolume !== settings.micVolume ||
    draft.encoder !== settings.encoder ||
    draft.codec !== settings.codec ||
    draft.outputDir !== settings.outputDir;

  const handleSubmit = async () => {
    setSaving(true);
    try {
      await onSave(draft);
    } finally {
      setSaving(false);
    }
  };

  const handleBrowseFolder = async () => {
    if (!isTauriRuntime() || browsing) return;
    setBrowsing(true);
    try {
      const picked = await invoke<string | null>("pick_clips_folder", {
        initialDir: draft.outputDir,
      });
      if (picked) {
        setDraft((prev) => ({ ...prev, outputDir: picked }));
      }
    } catch (err) {
      console.error("pick_clips_folder failed:", err);
    } finally {
      setBrowsing(false);
    }
  };

  const estRam = estimateRamMb(draft.bitrateMbps, draft.lookbackSeconds);

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col px-7 py-5">
      {/* Flat Header */}
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-rule pb-4">
        <div>
          <h1 className="text-2xl text-ink">Video &amp; Audio</h1>
          <p className="mt-0.5 text-sm text-ink-2">
            Customize resolution up to 2K, frame rate up to 90 fps, and bitrate independently.
          </p>
        </div>

        <div className="flex items-center gap-3">
          <span className={`text-xs font-medium ${isDirty ? "text-accent" : "text-muted"}`}>
            {isDirty ? "Unsaved changes" : "Saved"}
          </span>
          <button type="button" onClick={handleSubmit} disabled={saving} className="c-btn">
            <Save className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>{saving ? "Saving..." : "Save changes"}</span>
          </button>
        </div>
      </div>

      {/* Open 2-Column Flat Layout (single vertical divider, zero boxes) */}
      <div className="grid flex-1 grid-cols-12 gap-8 pt-5">
        {/* Left 7 cols: Independent Video Controls */}
        <section
          aria-label="Video capture settings"
          className="col-span-12 flex flex-col divide-y divide-rule lg:col-span-7 lg:border-r lg:border-rule lg:pr-8"
        >
          {/* Independent Resolution + FPS Row */}
          <div className="grid grid-cols-1 gap-4 pb-4 sm:grid-cols-12">
            <div className="sm:col-span-7">
              <h2 className="mb-2 text-xs font-semibold text-ink">Resolution (up to 2K)</h2>
              <div className="flex flex-wrap gap-1.5" role="group" aria-label="Output resolution">
                {RES_OPTIONS.map((opt) => (
                  <button
                    key={opt.value}
                    type="button"
                    aria-pressed={draft.scaleHeight === opt.value}
                    onClick={() => setDraft({ ...draft, scaleHeight: opt.value })}
                    className="c-chip c-num"
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="sm:col-span-5">
              <h2 className="mb-2 text-xs font-semibold text-ink">Frame rate (up to 90 fps)</h2>
              <div className="flex flex-wrap gap-1.5" role="group" aria-label="Frame rate">
                {FPS_OPTIONS.map((fps) => (
                  <button
                    key={fps}
                    type="button"
                    aria-pressed={draft.fps === fps}
                    onClick={() => setDraft({ ...draft, fps })}
                    className="c-chip c-num"
                  >
                    {fps} fps
                  </button>
                ))}
              </div>
            </div>
          </div>

          {/* Independent Custom Bitrate Slider */}
          <div className="py-4">
            <div className="mb-2 flex items-baseline justify-between gap-2">
              <label htmlFor="va-bitrate" className="text-sm font-medium text-ink">
                Custom bitrate
              </label>
              <div className="flex items-baseline gap-3 text-xs">
                <span className="c-num text-sm font-semibold text-accent">
                  {draft.bitrateMbps} Mbps
                </span>
                <span className="c-num text-muted">~{estRam} MB RAM</span>
              </div>
            </div>
            <input
              id="va-bitrate"
              type="range"
              min={4}
              max={80}
              step={2}
              value={draft.bitrateMbps}
              onChange={(e) => setDraft({ ...draft, bitrateMbps: Number(e.target.value) })}
              className="c-slider"
            />
            <div className="c-num mt-1.5 flex justify-between text-xs text-muted">
              <span>4 Mbps</span>
              <span>20 Mbps</span>
              <span>40 Mbps</span>
              <span>60 Mbps</span>
              <span>80 Mbps</span>
            </div>
          </div>

          {/* Capture Engine + Target Display */}
          <div className="grid grid-cols-1 gap-4 py-4 sm:grid-cols-2">
            <div>
              <label htmlFor="va-method" className="mb-1.5 block text-xs font-medium text-muted">
                Capture engine
              </label>
              <select
                id="va-method"
                value={draft.captureMethod}
                onChange={(e) =>
                  setDraft({ ...draft, captureMethod: e.target.value as CaptureMethod })
                }
                className="c-field"
              >
                <option value="dxgi">DXGI Zero-Copy (Default)</option>
                <option value="wgc-window">Game Window WGC (Best for RTX / True Stretch)</option>
                <option value="wgc-monitor">Monitor WGC (Windows 10/11 Capture)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-display" className="mb-1.5 block text-xs font-medium text-muted">
                Target display
              </label>
              <select
                id="va-display"
                value={draft.captureDisplay}
                onChange={(e) => setDraft({ ...draft, captureDisplay: e.target.value })}
                className="c-field"
              >
                <option value="auto">Auto (follow active game monitor)</option>
                {displays.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.label}
                  </option>
                ))}
              </select>
            </div>
          </div>

          {/* Lookback Duration */}
          <div className="py-4">
            <div className="mb-2 flex items-baseline justify-between gap-2">
              <label htmlFor="va-lookback" className="text-sm font-medium text-ink">
                Replay lookback duration
              </label>
              <span className="c-num text-sm font-semibold text-accent">
                {formatDuration(draft.lookbackSeconds)}
              </span>
            </div>
            <input
              id="va-lookback"
              type="range"
              min={15}
              max={600}
              step={15}
              value={draft.lookbackSeconds}
              onChange={(e) =>
                setDraft({ ...draft, lookbackSeconds: Number(e.target.value) })
              }
              className="c-slider"
            />
          </div>

          {/* Stretch 16:9 Toggle */}
          <label className="flex cursor-pointer items-center justify-between gap-6 pt-4">
            <div>
              <span className="block text-sm font-medium text-ink">
                Stretch 4:3 or 5:4 to 16:9 fullscreen
              </span>
              <span className="mt-0.5 block text-xs text-muted">
                Removes side black bars on stretched resolutions while preserving true BT.709 colors.
              </span>
            </div>
            <input
              type="checkbox"
              checked={draft.stretchTo169}
              onChange={(e) => setDraft({ ...draft, stretchTo169: e.target.checked })}
              className="c-switch"
            />
          </label>
        </section>

        {/* Right 5 cols: Audio Mixer & Encoder */}
        <section
          aria-label="Audio mixer and encoder settings"
          className="col-span-12 flex flex-col divide-y divide-rule lg:col-span-5"
        >
          <div className="flex flex-col gap-3 pb-4">
            <h2 className="text-xs font-semibold text-ink">Audio mixer (WASAPI)</h2>

            <label className="flex cursor-pointer items-center justify-between text-sm text-ink">
              <span>Game &amp; desktop audio</span>
              <input
                type="checkbox"
                checked={draft.captureSystemAudio}
                onChange={(e) =>
                  setDraft({ ...draft, captureSystemAudio: e.target.checked })
                }
                className="c-switch"
              />
            </label>

            {draft.captureSystemAudio && (
              <div className="flex items-center gap-3 text-xs text-muted">
                <label htmlFor="va-sysvol" className="w-12 shrink-0">
                  Level
                </label>
                <input
                  id="va-sysvol"
                  type="range"
                  min={0}
                  max={1.5}
                  step={0.05}
                  value={draft.systemVolume}
                  onChange={(e) =>
                    setDraft({ ...draft, systemVolume: parseFloat(e.target.value) })
                  }
                  className="c-slider"
                />
                <span className="c-num w-11 shrink-0 text-right font-medium text-ink">
                  {Math.round(draft.systemVolume * 100)}%
                </span>
              </div>
            )}
          </div>

          <div className="flex flex-col gap-3 py-4">
            <label className="flex cursor-pointer items-center justify-between text-sm text-ink">
              <span>Microphone audio</span>
              <input
                type="checkbox"
                checked={draft.captureMic}
                onChange={(e) => setDraft({ ...draft, captureMic: e.target.checked })}
                className="c-switch"
              />
            </label>

            {draft.captureMic && (
              <div className="flex items-center gap-3 text-xs text-muted">
                <label htmlFor="va-micvol" className="w-12 shrink-0">
                  Gain
                </label>
                <input
                  id="va-micvol"
                  type="range"
                  min={0}
                  max={1.5}
                  step={0.05}
                  value={draft.micVolume}
                  onChange={(e) =>
                    setDraft({ ...draft, micVolume: parseFloat(e.target.value) })
                  }
                  className="c-slider"
                />
                <span className="c-num w-11 shrink-0 text-right font-medium text-ink">
                  {Math.round(draft.micVolume * 100)}%
                </span>
              </div>
            )}
          </div>

          <div className="flex flex-col gap-3.5 pt-4">
            <h2 className="text-xs font-semibold text-ink">Encoder &amp; output</h2>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor="va-encoder" className="mb-1 block text-xs text-muted">
                  Hardware encoder
                </label>
                <select
                  id="va-encoder"
                  value={draft.encoder}
                  onChange={(e) =>
                    setDraft({ ...draft, encoder: e.target.value as EncoderPreference })
                  }
                  className="c-field"
                >
                  <option value="auto">Auto (Best)</option>
                  <option value="nvenc">NVIDIA NVENC</option>
                  <option value="qsv">Intel QuickSync</option>
                  <option value="amf">AMD AMF</option>
                  <option value="cpu">CPU (x264)</option>
                </select>
              </div>

              <div>
                <label htmlFor="va-codec" className="mb-1 block text-xs text-muted">
                  Video codec
                </label>
                <select
                  id="va-codec"
                  value={draft.codec}
                  onChange={(e) =>
                    setDraft({ ...draft, codec: e.target.value as VideoCodec })
                  }
                  className="c-field"
                >
                  <option value="h264">H.264</option>
                  <option value="hevc">HEVC / H.265</option>
                </select>
              </div>
            </div>

            {probe?.recommendedEncoder && (
              <p className="text-xs text-muted">
                Detected GPU encoder: <span className="text-ink-2">{probe.recommendedEncoder}</span>
              </p>
            )}

            <div>
              <label htmlFor="va-dir" className="mb-1 block text-xs text-muted">
                Clips output folder
              </label>
              <div className="flex items-stretch gap-1.5">
                <input
                  id="va-dir"
                  type="text"
                  value={draft.outputDir}
                  onChange={(e) => setDraft({ ...draft, outputDir: e.target.value })}
                  className="c-field min-w-0 flex-1 text-xs"
                />
                <button
                  type="button"
                  disabled={browsing}
                  onClick={() => void handleBrowseFolder()}
                  className="c-btn-sec shrink-0 px-3 text-xs"
                  title="Change the folder where Chronix saves clips"
                >
                  <FolderSearch className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                  <span>Change folder</span>
                </button>
                <button
                  type="button"
                  onClick={() => onOpenFolder(draft.outputDir)}
                  className="c-btn-sec shrink-0 px-2.5"
                  title="Open clips folder in File Explorer"
                  aria-label="Open clips folder in File Explorer"
                >
                  <FolderOpen className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} aria-hidden="true" />
                </button>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
};
