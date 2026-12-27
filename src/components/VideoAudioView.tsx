import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Save, ChevronDown } from "lucide-react";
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

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

interface Props {
  settings: AppSettings;
  probe: EncoderProbeResult | null;
  onSave: (updated: AppSettings) => Promise<void>;
}

const QUALITY_PRESETS = [
  {
    id: "light",
    label: "Light",
    spec: "720p, 6 Mbps",
    scaleHeight: 720,
    fps: 60,
    bitrateMbps: 6,
  },
  {
    id: "standard",
    label: "Standard",
    spec: "1080p, 12 Mbps",
    scaleHeight: 1080,
    fps: 60,
    bitrateMbps: 12,
  },
  {
    id: "sharp",
    label: "Sharp",
    spec: "1080p, 18 Mbps",
    scaleHeight: 1080,
    fps: 60,
    bitrateMbps: 18,
  },
];

export const VideoAudioView: React.FC<Props> = ({ settings, probe, onSave }) => {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);
  const [saving, setSaving] = useState(false);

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
      .catch(() => {});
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

  const estRam = estimateRamMb(draft.bitrateMbps, draft.lookbackSeconds);

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 flex-col gap-4 px-7 py-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl text-ink">Video &amp; Audio</h1>
          <p className="mt-0.5 text-sm text-ink-2">
            Pick a quality preset, adjust stretched-resolution scaling, and balance native WASAPI audio.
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

      {/* Main 12-Col Split */}
      <div className="grid grid-cols-12 gap-5">
        {/* Left 7 cols: Video Capture Settings */}
        <section
          aria-label="Video capture settings"
          className="c-panel col-span-12 flex flex-col divide-y divide-rule p-5 lg:col-span-7"
        >
          <div className="pb-4">
            <h2 className="text-sm font-semibold text-ink">Quality profile</h2>
            <p className="mt-0.5 text-xs text-muted">
              One-click presets for resolution, frame rate, and bitrate.
            </p>
            <div className="mt-2.5 flex flex-wrap gap-2" role="group" aria-label="Quality presets">
              {QUALITY_PRESETS.map((preset) => {
                const active =
                  draft.scaleHeight === preset.scaleHeight &&
                  draft.fps === preset.fps &&
                  draft.bitrateMbps === preset.bitrateMbps;
                return (
                  <button
                    key={preset.id}
                    type="button"
                    aria-pressed={active}
                    onClick={() =>
                      setDraft({
                        ...draft,
                        scaleHeight: preset.scaleHeight,
                        fps: preset.fps,
                        bitrateMbps: preset.bitrateMbps,
                      })
                    }
                    className="c-chip"
                  >
                    <span>{preset.label}</span>
                    <span className="c-num text-xs text-muted">{preset.spec}</span>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="grid grid-cols-1 gap-3.5 py-4 sm:grid-cols-2">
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

          <div className="grid grid-cols-1 gap-4 py-4 sm:grid-cols-3">
            <div>
              <label htmlFor="va-res" className="mb-1.5 block text-xs font-medium text-muted">
                Resolution
              </label>
              <select
                id="va-res"
                value={draft.scaleHeight}
                onChange={(e) =>
                  setDraft({ ...draft, scaleHeight: Number(e.target.value) })
                }
                className="c-field"
              >
                <option value={0}>Native monitor</option>
                <option value={1080}>1080p (Default)</option>
                <option value={720}>720p (Light)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-fps" className="mb-1.5 block text-xs font-medium text-muted">
                Frame rate
              </label>
              <select
                id="va-fps"
                value={draft.fps}
                onChange={(e) => setDraft({ ...draft, fps: Number(e.target.value) })}
                className="c-field"
              >
                <option value={60}>60 fps (Smooth)</option>
                <option value={30}>30 fps (Lower RAM)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-bitrate" className="mb-1.5 block text-xs font-medium text-muted">
                Bitrate
              </label>
              <select
                id="va-bitrate"
                value={draft.bitrateMbps}
                onChange={(e) =>
                  setDraft({ ...draft, bitrateMbps: Number(e.target.value) })
                }
                className="c-field"
              >
                <option value={6}>6 Mbps (Light)</option>
                <option value={10}>10 Mbps (Balanced)</option>
                <option value={12}>12 Mbps (Default)</option>
                <option value={18}>18 Mbps (Sharp)</option>
                <option value={25}>25 Mbps (Ultra)</option>
              </select>
            </div>
          </div>

          <div className="py-4">
            <div className="mb-2.5 flex flex-wrap items-baseline justify-between gap-2">
              <label htmlFor="va-lookback" className="text-sm font-medium text-ink">
                Replay lookback duration
              </label>
              <div className="flex items-baseline gap-3 text-xs">
                <span className="c-num text-sm font-semibold text-accent">
                  {formatDuration(draft.lookbackSeconds)}
                </span>
                <span className="c-num text-muted">~{estRam} MB RAM</span>
              </div>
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
            <div className="c-num mt-2 flex justify-between text-xs text-muted">
              <span>15 s</span>
              <span>2.5 min</span>
              <span>5 min</span>
              <span>7.5 min</span>
              <span>10 min</span>
            </div>
          </div>

          <label className="flex cursor-pointer items-center justify-between gap-6 pt-4">
            <div>
              <span className="block text-sm font-medium text-ink">
                Stretch 4:3 or 5:4 to 16:9 fullscreen
              </span>
              <span className="mt-0.5 block text-xs text-muted">
                Removes side black bars when playing stretched resolutions like 1440x1080.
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

        {/* Right 5 cols: Audio Mixer & Advanced Drawer */}
        <section
          aria-label="Audio mixer and advanced encoder settings"
          className="c-panel col-span-12 flex flex-col divide-y divide-rule p-5 lg:col-span-5"
        >
          <div className="pb-4">
            <h2 className="text-sm font-semibold text-ink">Audio mixer (WASAPI)</h2>
            <p className="mt-0.5 text-xs text-muted">
              Direct Windows loopback audio with zero virtual cables.
            </p>
          </div>

          <div className="flex flex-col gap-3 py-5">
            <label className="flex cursor-pointer items-center justify-between text-sm font-medium text-ink">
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

          <div className="flex flex-col gap-3 py-5">
            <label className="flex cursor-pointer items-center justify-between text-sm font-medium text-ink">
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

          <details className="group pt-4">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 text-sm font-medium text-ink">
              <span>Advanced encoder &amp; folder</span>
              <ChevronDown
                className="h-4 w-4 shrink-0 text-muted transition-transform duration-150 group-open:rotate-180"
                strokeWidth={1.75}
                aria-hidden="true"
              />
            </summary>

            <div className="mt-4 flex flex-col gap-3.5">
              <div>
                <label htmlFor="va-encoder" className="mb-1.5 block text-xs text-muted">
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
                  <option value="auto">Auto (Recommended)</option>
                  <option value="nvenc">NVIDIA NVENC</option>
                  <option value="qsv">Intel QuickSync</option>
                  <option value="amf">AMD AMF</option>
                  <option value="cpu">CPU (libx264)</option>
                </select>
                {probe?.recommendedEncoder && (
                  <p className="mt-1 text-xs text-muted">
                    Detected: <span className="text-ink-2">{probe.recommendedEncoder}</span>
                  </p>
                )}
              </div>

              <div>
                <label htmlFor="va-codec" className="mb-1.5 block text-xs text-muted">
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
                  <option value="h264">H.264 (Widest compatibility)</option>
                  <option value="hevc">HEVC / H.265 (Smaller files)</option>
                </select>
              </div>

              <div>
                <label htmlFor="va-dir" className="mb-1.5 block text-xs text-muted">
                  Clips output folder
                </label>
                <input
                  id="va-dir"
                  type="text"
                  value={draft.outputDir}
                  onChange={(e) => setDraft({ ...draft, outputDir: e.target.value })}
                  className="c-field text-xs"
                />
              </div>
            </div>
          </details>
        </section>
      </div>
    </div>
  );
};
