import React, { useEffect, useState } from "react";
import { Save, ChevronDown, Check } from "lucide-react";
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
    spec: "720p / 60 FPS / 6 Mbps",
    desc: "Lowest RAM footprint for mid-range laptops.",
    scaleHeight: 720,
    fps: 60,
    bitrateMbps: 6,
  },
  {
    id: "standard",
    label: "Standard",
    spec: "1080p / 60 FPS / 12 Mbps",
    desc: "Crisp, smooth, and recommended for most PCs.",
    scaleHeight: 1080,
    fps: 60,
    bitrateMbps: 12,
  },
  {
    id: "sharp",
    label: "Sharp",
    spec: "1080p / 60 FPS / 18 Mbps",
    desc: "Higher detail for video editing or YouTube.",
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
    <div className="mx-auto flex w-full max-w-[1280px] flex-1 flex-col">
      {/* Flush Header Strip */}
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-hair-strong px-7 py-5">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-ink">Video &amp; Audio</h1>
          <p className="mt-1 text-sm text-slate">
            Pick a 1-click quality preset or customize resolution, stretched screen handling, and audio levels.
          </p>
        </div>

        <div className="flex items-center gap-3">
          <span
            className={`text-xs font-medium ${
              isDirty ? "text-signal-hi" : "text-slate"
            }`}
          >
            {isDirty ? "Unsaved changes" : "All changes saved"}
          </span>
          <button
            type="button"
            onClick={handleSubmit}
            disabled={saving}
            className="deck-btn-primary"
          >
            <Save className="h-4 w-4 shrink-0" strokeWidth={1.75} aria-hidden="true" />
            <span>{saving ? "Saving…" : "Save Changes"}</span>
          </button>
        </div>
      </div>

      {/* Main 12-Col Architectural Split */}
      <div className="grid flex-1 grid-cols-12">
        {/* Left 7 cols: Video Quality */}
        <div className="col-span-12 flex flex-col border-b border-hair-strong lg:col-span-7 lg:border-b-0 lg:border-r lg:border-hair">
          <div className="border-b border-hair px-7 py-4">
            <h2 className="text-sm font-semibold text-ink">Video Quality Presets</h2>
            <p className="mt-0.5 text-xs text-slate">
              Not sure what bitrate to choose? Click one of the presets below.
            </p>
          </div>

          <div
            role="radiogroup"
            aria-label="Video quality presets"
            className="grid grid-cols-1 gap-3 border-b border-hair p-6 sm:grid-cols-3"
          >
            {QUALITY_PRESETS.map((preset) => {
              const active =
                draft.scaleHeight === preset.scaleHeight &&
                draft.fps === preset.fps &&
                draft.bitrateMbps === preset.bitrateMbps;
              return (
                <label key={preset.id} className="deck-radio-cell px-4 py-3.5">
                  <input
                    type="radio"
                    name="quality-preset"
                    checked={active}
                    onChange={() =>
                      setDraft({
                        ...draft,
                        scaleHeight: preset.scaleHeight,
                        fps: preset.fps,
                        bitrateMbps: preset.bitrateMbps,
                      })
                    }
                    className="sr-only"
                  />
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-display text-sm font-semibold text-ink">
                      {preset.label}
                    </span>
                    {active && (
                      <Check
                        className="h-4 w-4 shrink-0 text-signal-hi"
                        strokeWidth={2.2}
                        aria-hidden="true"
                      />
                    )}
                  </div>
                  <span className="text-xs font-medium tabular-nums text-signal-hi">
                    {preset.spec}
                  </span>
                  <span className="text-xs text-slate">{preset.desc}</span>
                </label>
              );
            })}
          </div>

          {/* Fine-Tune Controls */}
          <div className="grid grid-cols-1 gap-4 border-b border-hair p-7 sm:grid-cols-3">
            <div>
              <label htmlFor="va-res" className="mb-1.5 block text-xs font-medium text-slate">
                Resolution
              </label>
              <select
                id="va-res"
                value={draft.scaleHeight}
                onChange={(e) =>
                  setDraft({ ...draft, scaleHeight: Number(e.target.value) })
                }
                className="deck-field"
              >
                <option value={0}>Native monitor</option>
                <option value={1080}>1080p (Default)</option>
                <option value={720}>720p (Ultra Light)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-fps" className="mb-1.5 block text-xs font-medium text-slate">
                Frame Rate
              </label>
              <select
                id="va-fps"
                value={draft.fps}
                onChange={(e) => setDraft({ ...draft, fps: Number(e.target.value) })}
                className="deck-field"
              >
                <option value={60}>60 FPS (Smooth)</option>
                <option value={30}>30 FPS (Lower RAM)</option>
              </select>
            </div>

            <div>
              <label htmlFor="va-bitrate" className="mb-1.5 block text-xs font-medium text-slate">
                Bitrate ({draft.bitrateMbps} Mbps)
              </label>
              <select
                id="va-bitrate"
                value={draft.bitrateMbps}
                onChange={(e) =>
                  setDraft({ ...draft, bitrateMbps: Number(e.target.value) })
                }
                className="deck-field"
              >
                <option value={6}>6 Mbps (Light)</option>
                <option value={10}>10 Mbps (Balanced)</option>
                <option value={12}>12 Mbps (Default)</option>
                <option value={18}>18 Mbps (High)</option>
                <option value={25}>25 Mbps (Ultra)</option>
              </select>
            </div>
          </div>

          {/* Custom Lookback Range */}
          <div className="border-b border-hair p-7">
            <div className="mb-2 flex flex-wrap items-baseline justify-between gap-2 text-xs">
              <label htmlFor="va-lookback" className="font-medium text-ink">
                Replay lookback duration:{" "}
                <span className="font-mono tabular-nums text-signal-hi">
                  {formatDuration(draft.lookbackSeconds)}
                </span>
              </label>
              <span className="tabular-nums text-slate">
                Estimated RAM: <strong className="font-medium text-ink">~{estRam} MB</strong>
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
              className="deck-fader"
            />
            <div className="mt-1.5 flex justify-between text-xs tabular-nums text-muted">
              <span>15 sec</span>
              <span>2.5 min</span>
              <span>5 min</span>
              <span>7.5 min</span>
              <span>10 min</span>
            </div>
          </div>

          {/* Stretch 16:9 Toggle */}
          <label className="flex cursor-pointer items-center justify-between gap-4 border-b border-hair px-7 py-5">
            <div>
              <p className="text-sm font-medium text-ink">
                Force 16:9 fullscreen (remove black bars)
              </p>
              <p className="mt-0.5 text-xs text-slate">
                Automatically stretches 4:3 or 5:4 stretched resolutions (such as 1440×1080) to full 16:9.
              </p>
            </div>
            <input
              type="checkbox"
              checked={draft.stretchTo169}
              onChange={(e) => setDraft({ ...draft, stretchTo169: e.target.checked })}
              className="deck-switch"
            />
          </label>
        </div>

        {/* Right 5 cols: Recessed Audio Mixer + Progressive Advanced Drawer */}
        <div className="deck-well col-span-12 flex flex-col lg:col-span-5">
          <div className="border-b border-hair px-7 py-4">
            <h2 className="text-sm font-semibold text-ink">Audio Mixer (Windows WASAPI)</h2>
            <p className="mt-0.5 text-xs text-slate">
              Captures game audio and microphone natively with zero virtual cables.
            </p>
          </div>

          <div className="divide-y divide-hair border-b border-hair">
            <div className="flex flex-col gap-3 p-7">
              <label className="flex cursor-pointer items-center justify-between text-sm font-medium text-ink">
                <span>Game &amp; desktop audio</span>
                <input
                  type="checkbox"
                  checked={draft.captureSystemAudio}
                  onChange={(e) =>
                    setDraft({ ...draft, captureSystemAudio: e.target.checked })
                  }
                  className="deck-switch"
                />
              </label>
              {draft.captureSystemAudio && (
                <div className="flex items-center gap-3 text-xs text-slate">
                  <label htmlFor="va-sysvol" className="w-14 shrink-0">
                    Volume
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
                    className="deck-fader"
                  />
                  <span className="w-11 shrink-0 text-right font-mono tabular-nums text-ink">
                    {Math.round(draft.systemVolume * 100)}%
                  </span>
                </div>
              )}
            </div>

            <div className="flex flex-col gap-3 p-7">
              <label className="flex cursor-pointer items-center justify-between text-sm font-medium text-ink">
                <span>Microphone audio</span>
                <input
                  type="checkbox"
                  checked={draft.captureMic}
                  onChange={(e) => setDraft({ ...draft, captureMic: e.target.checked })}
                  className="deck-switch"
                />
              </label>
              {draft.captureMic && (
                <div className="flex items-center gap-3 text-xs text-slate">
                  <label htmlFor="va-micvol" className="w-14 shrink-0">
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
                    className="deck-fader"
                  />
                  <span className="w-11 shrink-0 text-right font-mono tabular-nums text-ink">
                    {Math.round(draft.micVolume * 100)}%
                  </span>
                </div>
              )}
            </div>
          </div>

          {/* Collapsible Advanced Technical Drawer */}
          <details className="group border-b border-hair">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 px-7 py-4 text-sm font-medium text-ink transition-colors duration-100 hover:bg-surface">
              <span>Advanced settings (optional)</span>
              <ChevronDown
                className="h-4 w-4 shrink-0 text-slate transition-transform duration-150 group-open:rotate-180"
                strokeWidth={1.75}
                aria-hidden="true"
              />
            </summary>

            <div className="flex flex-col gap-4 border-t border-hair px-7 py-5">
              <div>
                <label htmlFor="va-encoder" className="mb-1.5 block text-xs font-medium text-slate">
                  Hardware Encoder
                </label>
                <select
                  id="va-encoder"
                  value={draft.encoder}
                  onChange={(e) =>
                    setDraft({ ...draft, encoder: e.target.value as EncoderPreference })
                  }
                  className="deck-field"
                >
                  <option value="auto">Auto (Recommended)</option>
                  <option value="nvenc">NVIDIA NVENC</option>
                  <option value="qsv">Intel QuickSync</option>
                  <option value="amf">AMD AMF</option>
                  <option value="cpu">CPU (libx264)</option>
                </select>
                {probe?.recommendedEncoder && (
                  <p className="mt-1 text-xs text-slate">
                    Detected:{" "}
                    <span className="font-mono text-ink">{probe.recommendedEncoder}</span>
                  </p>
                )}
              </div>

              <div>
                <label htmlFor="va-codec" className="mb-1.5 block text-xs font-medium text-slate">
                  Video Codec
                </label>
                <select
                  id="va-codec"
                  value={draft.codec}
                  onChange={(e) =>
                    setDraft({ ...draft, codec: e.target.value as VideoCodec })
                  }
                  className="deck-field"
                >
                  <option value="h264">H.264 (Best compatibility)</option>
                  <option value="hevc">HEVC / H.265 (Smaller file sizes)</option>
                </select>
              </div>

              <div>
                <label htmlFor="va-dir" className="mb-1.5 block text-xs font-medium text-slate">
                  Clips Output Folder
                </label>
                <input
                  id="va-dir"
                  type="text"
                  value={draft.outputDir}
                  onChange={(e) => setDraft({ ...draft, outputDir: e.target.value })}
                  className="deck-field font-mono text-xs"
                />
              </div>
            </div>
          </details>
        </div>
      </div>
    </div>
  );
};
