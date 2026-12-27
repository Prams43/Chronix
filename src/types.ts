export type EncoderPreference = "auto" | "nvenc" | "qsv" | "amf" | "cpu";
export type VideoCodec = "h264" | "hevc";
export type CaptureMethod = "dxgi" | "wgc-monitor" | "wgc-window";

export interface DisplayInfo {
  id: string;
  label: string;
  adapterName: string;
  width: number;
  height: number;
  left: number;
  top: number;
  isPrimary: boolean;
}

export type OverlayKeyboardStyleId =
  | "slant-wire"
  | "tactile-3d"
  | "chronix-crimson"
  | "minimal-ghost"
  | "arcade-contrast"
  | "atk-f1"
  | "scyrox"
  | "wlmouse"
  | "razer"
  | "superlight";

export type OverlayMouseStyleId =
  | "tapered-wire"
  | "ergo-3d"
  | "chronix-taper"
  | "ghost-ergo"
  | "arcade-lr"
  | "atk-f1"
  | "scyrox"
  | "wlmouse"
  | "razer"
  | "superlight";

export type OverlayStyleId = OverlayKeyboardStyleId;

export type OverlayPositionId =
  | "bottom-left"
  | "bottom-right"
  | "top-left"
  | "top-right"
  | "bottom-center"
  | "custom";

export interface WatchedGame {
  name: string;
  processName: string;
  enabled: boolean;
}

export interface InputOverlayState {
  keysMask: number;
  mouseMask: number;
  mouseX: number;
  mouseY: number;
  scroll: number;
}

export interface AppSettings {
  lookbackSeconds: number;
  fps: number;
  bitrateMbps: number;
  encoder: EncoderPreference;
  codec: VideoCodec;
  scaleHeight: number;
  stretchTo169: boolean;
  captureMethod: CaptureMethod;
  captureDisplay: string;
  autoClipValorantKills: boolean;
  autoClipMinKills: number;
  autoClipPreSeconds: number;
  autoClipPostSeconds: number;
  autoClipSilent: boolean;
  autoClipAlwaysDetect: boolean;
  autoClipCombineReel: boolean;
  saveHotkey: string;
  outputDir: string;
  captureSystemAudio: boolean;
  captureMic: boolean;
  systemVolume: number;
  micVolume: number;
  autoRecordGames: boolean;
  minimizeToTrayOnClose: boolean;
  watchedGames: WatchedGame[];
  overlayEnabled: boolean;
  overlayStyle: OverlayStyleId;
  overlayKeyboardStyle: OverlayKeyboardStyleId;
  overlayMouseStyle: OverlayMouseStyleId;
  permanentDeleteClips: boolean;
  overlayScale: number;
  overlayOpacity: number;
  overlayShowKeyboard: boolean;
  overlayShowMouse: boolean;
  overlayShowMouseRadar: boolean;
  overlayCompactKeys: boolean;
  overlayPosition: OverlayPositionId;
  overlayX: number;
  overlayY: number;
  overlayLocked: boolean;
}

export interface RingBufferStats {
  bufferedSeconds: number;
  targetSeconds: number;
  ramBytes: number;
  chunkCount: number;
}

export interface RecorderStatus {
  isRecording: boolean;
  activeEncoder: string | null;
  activeCaptureBackend: string | null;
  activeGame: string | null;
  ffmpegReady: boolean;
  lastError: string | null;
  sessionKillsDetected: number;
  sessionAutoClipsSaved: number;
  reelKills: number;
  reelSegments: number;
  reelDurationSec: number;
  buffer: RingBufferStats;
}

export interface SavedClipResult {
  path: string;
  filename: string;
  sizeBytes: number;
  durationHintSec: number;
  saveMs: number;
}

export interface EncoderProbeResult {
  ffmpegReady: boolean;
  ffmpegPath: string | null;
  availableEncoders: string[];
  recommendedEncoder: string;
}

export interface ClipItem {
  path: string;
  filename: string;
  gameTag: string;
  sizeBytes: number;
  modifiedEpochMs: number;
  durationSeconds: number;
}

export const EMPTY_INPUT_STATE: InputOverlayState = {
  keysMask: 0,
  mouseMask: 0,
  mouseX: 0,
  mouseY: 0,
  scroll: 0,
};

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  const idx = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / Math.pow(1024, idx);
  return `${value.toFixed(idx >= 2 ? 1 : 0)} ${units[idx]}`;
}

export function formatDuration(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const mins = Math.floor(s / 60);
  const secs = s % 60;
  return `${mins}:${secs.toString().padStart(2, "0")}`;
}

export function estimateRamMb(bitrateMbps: number, lookbackSeconds: number): number {
  const mbPerSec = (bitrateMbps / 8 + 0.024) * 1.08;
  return Math.round(mbPerSec * lookbackSeconds);
}
