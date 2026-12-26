export type Quality = 'native' | '1080p' | '720p'
export type BitratePreset = 'standard' | 'high' | 'ultra'
export type RecordMode = 'fullscreen' | 'window' | 'region'
export type BubbleSize = 'small' | 'medium' | 'large'
export type ThemeMode = 'light' | 'dark'
export type PrimaryColor =
  | 'red'
  | 'orange'
  | 'yellow'
  | 'green'
  | 'blue'
  | 'cyan'
  | 'purple'
  | 'gray'

export interface RegionRect {
  x: number
  y: number
  width: number
  height: number
}

export interface RecordingOptions {
  fps: number
  quality: Quality
  bitrate: BitratePreset
  saturation: number
  mode: RecordMode
  window_id: number | null
  window_title: string | null
  window_width: number | null
  window_height: number | null
  region: RegionRect | null
  system_audio: boolean
  microphone: boolean
  show_cursor: boolean
}

export interface Settings {
  save_dir: string
  bubble_position: [number, number] | null
  bubble_size: BubbleSize
  bubble_opacity: number
  bubble_show_timer: boolean
  hide_main: boolean
  restore_main: boolean
  theme: ThemeMode
  primary_color: PrimaryColor
  hotkey: string
  memory_poll_ms: number
}

export interface HotkeyStatus {
  registered: boolean
  error: string | null
}

export interface AppConfig {
  options: RecordingOptions
  settings: Settings
}

export interface Recording {
  id: string
  name: string
  path: string
  created_at: number
  duration_ms: number
  size: number
  width: number
  height: number
  fps: number
  has_audio: boolean
}

export interface RecorderStatus {
  active: boolean
  paused: boolean
  elapsed_ms: number
}

export interface FinishedPayload {
  recording: Recording | null
  error: string | null
}

export interface BubbleOpenPayload {
  settings: Settings
  status: RecorderStatus
}

export interface RegionSelectedPayload {
  region: RegionRect
}

export interface WindowInfo {
  id: number
  title: string
  process: string
  width: number
  height: number
}

export interface PrimaryDisplay {
  width: number
  height: number
  scale_factor: number
}

export type Page = 'record' | 'settings'

export const BUBBLE_DIAMETERS: Record<BubbleSize, number> = {
  small: 108,
  medium: 132,
  large: 156,
}
