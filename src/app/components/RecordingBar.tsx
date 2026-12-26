import { Button } from 'antd'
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
        <Button onClick={onTogglePause} disabled={busy} icon={status.paused ? <PlayIcon size={14} /> : <PauseIcon size={14} />}>
          {status.paused ? '继续' : '暂停'}
        </Button>
        <Button type="primary" danger onClick={onStop} loading={busy} icon={<StopIcon size={14} />}>
          停止录制
        </Button>
      </div>
    </div>
  )
}
