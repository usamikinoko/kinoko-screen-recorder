import { invoke } from '@tauri-apps/api/core'
import type {
  AppConfig,
  FinishedPayload,
  RecorderStatus,
  Recording,
  RecordingOptions,
} from './types'

export const api = {
  getConfig: () => invoke<AppConfig>('get_config'),
  updateConfig: (config: AppConfig) => invoke<AppConfig>('update_config', { config }),
  listRecordings: () => invoke<Recording[]>('list_recordings'),
  openRecording: (id: string) => invoke<void>('open_recording', { id }),
  revealRecording: (id: string) => invoke<void>('reveal_recording', { id }),
  deleteRecording: (id: string) => invoke<void>('delete_recording', { id }),
  openSaveDir: () => invoke<void>('open_save_dir'),
  startRecording: (options: RecordingOptions) => invoke<RecorderStatus>('start_recording', { options }),
  stopRecording: () => invoke<FinishedPayload>('stop_recording'),
  setPaused: (paused: boolean) => invoke<RecorderStatus>('set_paused', { paused }),
  status: () => invoke<RecorderStatus>('get_recording_status'),
}

export const events = {
  finished: 'recording-finished',
  state: 'recording-state',
  started: 'recording-started',
  bubbleOpen: 'bubble-open',
} as const

export type { FinishedPayload }
