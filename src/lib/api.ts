import { invoke } from '@tauri-apps/api/core'
import type {
  AppConfig,
  FinishedPayload,
  PrimaryDisplay,
  RecorderStatus,
  Recording,
  RecordingOptions,
  WindowInfo,
} from './types'

export const api = {
  getConfig: () => invoke<AppConfig>('get_config'),
  updateConfig: (config: AppConfig) => invoke<AppConfig>('update_config', { config }),
  saveBubblePosition: (x: number, y: number) => invoke<void>('save_bubble_position', { x, y }),
  resetBubblePosition: () => invoke<AppConfig>('reset_bubble_position'),
  listWindows: () => invoke<WindowInfo[]>('list_windows'),
  getPrimaryDisplay: () => invoke<PrimaryDisplay>('get_primary_display'),
  beginRegionSelection: () => invoke<void>('begin_region_selection'),
  completeRegionSelection: (x: number, y: number, width: number, height: number) =>
    invoke<void>('complete_region_selection', { x, y, width, height }),
  cancelRegionSelection: () => invoke<void>('cancel_region_selection'),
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
  regionSelected: 'region-selected',
} as const
