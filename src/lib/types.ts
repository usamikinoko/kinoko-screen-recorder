export type Quality = '1080p' | '720p'
export type BubbleCorner = 'bottom-right' | 'bottom-left' | 'top-right' | 'top-left'
export type BubbleSize = 'small' | 'medium' | 'large'

export interface RecordingOptions {
  fps: number
  quality: Quality
  system_audio: boolean
  microphone: boolean
  show_cursor: boolean
}

export interface Settings {
  save_dir: string
  bubble_corner: BubbleCorner
  bubble_size: BubbleSize
  bubble_opacity: number
  bubble_show_timer: boolean
  hide_main: boolean
  restore_main: boolean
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

export type Page = 'record' | 'settings'

export const BUBBLE_DIAMETERS: Record<BubbleSize, number> = {
  small: 108,
  medium: 132,
  large: 156,
}
