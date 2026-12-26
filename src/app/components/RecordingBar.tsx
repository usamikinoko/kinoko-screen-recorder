import type { RecorderStatus } from '../../lib/types'
import { formatClock } from '../../lib/format'
import { PauseIcon, PlayIcon, StopIcon } from './Icons'

interface RecordingBarProps {
  status: RecorderStatus
  busy: boolean
  onTogglePause: () => void
  onStop: () => void
}

export function RecordingBar({ status, busy, onTogglePause, onStop }: RecordingBarProps) {
  return (
    <div className={`recording-bar ${status.paused ? 'paused' : ''}`}>
      <div className="recording-info">
        <span className="live-dot" />
        <span className="recording-timer">{formatClock(status.elapsed_ms)}</span>
        <span className="recording-label">{status.paused ? '已暂停' : '录制中'}</span>
      </div>
      <div className="recording-actions">
        <button type="button" className="btn secondary" onClick={onTogglePause} disabled={busy}>
          {status.paused ? <PlayIcon size={16} /> : <PauseIcon size={16} />}
          {status.paused ? '继续' : '暂停'}
        </button>
        <button type="button" className="btn danger" onClick={onStop} disabled={busy}>
          <StopIcon size={16} />
          停止录制
        </button>
      </div>
    </div>
  )
}
