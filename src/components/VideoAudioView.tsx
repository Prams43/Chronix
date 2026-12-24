import React, { useEffect, useState } from "react";
import { Save, ChevronDown } from "lucide-react";
import {
  AppSettings,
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
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const isDirty =
    draft.lookbackSeconds !== settings.lookbackSeconds ||
    draft.scaleHeight !== settings.scaleHeight ||
    draft.fps !== settings.fps ||
    draft.bitrateMbps !== settings.bitrateMbps ||
    draft.stretchTo169 !== settings.stretchTo169 ||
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
    <div className="mx-auto flex w-full max-w-[1200px] flex-1 flex-col gap-10 px-8 py-8">
      {/* Header Band */}
      <div className="flex flex-wrap items-end justify-between gap-6 border-b border-rule pb-6">
        <div>
          <h1 className="text-3xl text-ink">Video &amp; Audio</h1>
          <p className="mt-2 max-w-[54ch] text-sm text-ink-2">
            Choose a quality profile, configure stretched-resolution handling, and balance native WASAPI audio levels.
          </p>
        </div>

        <div className="flex items-center gap-4">
          <span className={`text-xs ${isDirty ? "text-accent" : "text-muted"}`}>
            {isDirty ? "Unsaved changes" : "Saved"}
          </span>
          <button
            type="button"
            onClick={handleSubmit}
            disabled={saving}
            className="v-btn"
          >
            <Save className="h-4 w-4 shrink-0" strokeWidth={1.6} aria-hidden="true" />
            <span>{saving ? "Saving..." : "Save changes"}</span>
          </button>
        </div>
      </div>

      {/* Main 2-Column Ruled Layout */}
      <div className="grid grid-cols-12 gap-10">
        {/* Left 7 cols: Video Profile & Capture Parameters */}
        <section
          aria-label="Video capture settings"
          className="col-span-12 flex flex-col divide-y divide-rule border-t border-rule lg:col-span-7"
        >
          {/* Quality Preset Pills */}
          <div className="py-5">
            <h2 className="text-base text-ink">Quality profile</h2>
            <p className="mt-1 text-xs text-muted">
              One-click presets for resolution, frame rate, and bitrate.
            </p>

            <div className="mt-4 flex flex-wrap gap-2" role="group" aria-label="Quality presets">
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
                    className="v-pill"
                  >
                    <span>{preset.label}</span>
                    <span className="v-num text-xs text-muted">{preset.spec}</span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Fine-Tune Selects */}
          <div className="grid grid-cols-1 gap-4 py-5 sm:grid-cols-3">
            <div>
              <label htmlFor="va-res" className="mb-1.5 block text-xs text-muted">
                Resolution
              </label>
              <select
                id="va-res"
                value={draft.scaleHeight}
                onChange={(e) =>
                  setDraft({ ...draft, scaleHeight: Number(e.target.value) })
                }
                className="v-field"
              >
                <option value={0}>Native monitor</option>
                <option value={1080}>1080p (Default)</option>
                <option value={720}>720p (Light)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-fps" className="mb-1.5 block text-xs text-muted">
                Frame rate
              </label>
              <select
                id="va-fps"
                value={draft.fps}
                onChange={(e) => setDraft({ ...draft, fps: Number(e.target.value) })}
                className="v-field"
              >
                <option value={60}>60 fps (Smooth)</option>
                <option value={30}>30 fps (Lower RAM)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-bitrate" className="mb-1.5 block text-xs text-muted">
                Bitrate
              </label>
              <select
                id="va-bitrate"
                value={draft.bitrateMbps}
                onChange={(e) =>
                  setDraft({ ...draft, bitrateMbps: Number(e.target.value) })
                }
                className="v-field"
              >
                <option value={6}>6 Mbps (Light)</option>
                <option value={10}>10 Mbps (Balanced)</option>
                <option value={12}>12 Mbps (Default)</option>
                <option value={18}>18 Mbps (Sharp)</option>
                <option value={25}>25 Mbps (Ultra)</option>
              </select>
            </div>
          </div>

          {/* Lookback Duration Slider */}
          <div className="py-5">
            <div className="mb-3 flex flex-wrap items-baseline justify-between gap-2">
              <label htmlFor="va-lookback" className="text-sm font-normal text-ink">
                Replay lookback duration
              </label>
              <div className="flex items-baseline gap-4 text-xs">
                <span className="v-num text-base text-accent">
                  {formatDuration(draft.lookbackSeconds)}
                </span>
                <span className="v-num text-muted">~{estRam} MB RAM</span>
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
              className="v-slider"
            />
            <div className="v-num mt-2 flex justify-between text-xs text-muted">
              <span>15 s</span>
              <span>2.5 min</span>
              <span>5 min</span>
              <span>7.5 min</span>
              <span>10 min</span>
            </div>
          </div>

          {/* Stretch 16:9 Switch */}
          <label className="flex cursor-pointer items-center justify-between gap-6 py-5">
            <div>
              <span className="block text-sm font-normal text-ink">
                Stretch 4:3 or 5:4 to 16:9 fullscreen
              </span>
              <span className="mt-0.5 block text-xs text-muted">
                Eliminates side black bars when playing stretched resolutions such as 1440x1080.
              </span>
            </div>
            <input
              type="checkbox"
              checked={draft.stretchTo169}
              onChange={(e) => setDraft({ ...draft, stretchTo169: e.target.checked })}
              className="v-switch"
            />
          </label>
        </section>

        {/* Right 5 cols: WASAPI Audio Mixer & Advanced Drawer */}
        <section
          aria-label="Audio mixer and advanced encoder settings"
          className="col-span-12 flex flex-col divide-y divide-rule border-t border-rule lg:col-span-5"
        >
          <div className="py-5">
            <h2 className="text-base text-ink">Audio mixer (WASAPI)</h2>
            <p className="mt-1 text-xs text-muted">
              Direct Windows loopback audio with zero virtual cables.
            </p>
          </div>

          {/* Game Audio Channel */}
          <div className="flex flex-col gap-3.5 py-5">
            <label className="flex cursor-pointer items-center justify-between text-sm font-normal text-ink">
              <span>Game &amp; desktop audio</span>
              <input
                type="checkbox"
                checked={draft.captureSystemAudio}
                onChange={(e) =>
                  setDraft({ ...draft, captureSystemAudio: e.target.checked })
                }
                className="v-switch"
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
                  className="v-slider"
                />
                <span className="v-num w-11 shrink-0 text-right text-ink">
                  {Math.round(draft.systemVolume * 100)}%
                </span>
              </div>
            )}
          </div>

          {/* Microphone Channel */}
          <div className="flex flex-col gap-3.5 py-5">
            <label className="flex cursor-pointer items-center justify-between text-sm font-normal text-ink">
              <span>Microphone audio</span>
              <input
                type="checkbox"
                checked={draft.captureMic}
                onChange={(e) => setDraft({ ...draft, captureMic: e.target.checked })}
                className="v-switch"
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
                  className="v-slider"
                />
                <span className="v-num w-11 shrink-0 text-right text-ink">
                  {Math.round(draft.micVolume * 100)}%
                </span>
              </div>
            )}
          </div>

          {/* Collapsible Advanced Settings */}
          <details className="group py-4">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 text-sm font-normal text-ink">
              <span>Advanced encoder &amp; folder</span>
              <ChevronDown
                className="h-4 w-4 shrink-0 text-muted transition-transform duration-150 group-open:rotate-180"
                strokeWidth={1.6}
                aria-hidden="true"
              />
            </summary>

            <div className="mt-4 flex flex-col gap-4 pt-2">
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
                  className="v-field"
                >
                  <option value="auto">Auto (Recommended)</option>
                  <option value="nvenc">NVIDIA NVENC</option>
                  <option value="qsv">Intel QuickSync</option>
                  <option value="amf">AMD AMF</option>
                  <option value="cpu">CPU (libx264)</option>
                </select>
                {probe?.recommendedEncoder && (
                  <p className="mt-1.5 text-xs text-muted">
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
                  className="v-field"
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
                  className="v-field text-xs"
                />
              </div>
            </div>
          </details>
        </section>
      </div>
    </div>
  );
};
