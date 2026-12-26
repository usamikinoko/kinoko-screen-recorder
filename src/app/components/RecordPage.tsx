import type { RecorderStatus, Recording, RecordingOptions } from '../../lib/types'
import { CursorIcon, MicIcon, RecordIcon, VolumeIcon } from './Icons'
import { HistoryList } from './HistoryList'
import { RecordingBar } from './RecordingBar'
import { Segmented } from './Segmented'
import { Switch } from './Switch'
import { ToggleCard } from './ToggleCard'

interface RecordPageProps {
  options: RecordingOptions
  status: RecorderStatus
  recordings: Recording[]
  starting: boolean
  busy: boolean
  onOptionsChange: (options: RecordingOptions) => void
  onStart: () => void
  onTogglePause: () => void
  onStop: () => void
  onOpenRecording: (id: string) => void
  onRevealRecording: (id: string) => void
  onDeleteRecording: (id: string) => void
}

export function RecordPage({
  options,
  status,
  recordings,
  starting,
  busy,
  onOptionsChange,
  onStart,
  onTogglePause,
  onStop,
  onOpenRecording,
  onRevealRecording,
  onDeleteRecording,
}: RecordPageProps) {
  const locked = status.active
  const statusLabel = status.active ? (status.paused ? '已暂停' : '录制中') : '就绪'
  const statusClass = status.active ? (status.paused ? 'paused' : 'live') : ''

  return (
    <div className="page">
      <div className="page-head">
        <h1>录制</h1>
        <span className={`status-pill ${statusClass}`}>
          <span className="status-dot" />
          {statusLabel}
        </span>
      </div>

      <section className="card options-card">
        <div className="option-row">
          <div className="option-label">画质</div>
          <Segmented
            value={options.quality}
            options={[
              { value: '1080p', label: '1080p' },
              { value: '720p', label: '720p' },
            ]}
            onChange={(quality) => onOptionsChange({ ...options, quality })}
            disabled={locked}
          />
        </div>
        <div className="option-row">
          <div className="option-label">帧率</div>
          <Segmented
            value={options.fps}
            options={[
              { value: 30, label: '30 fps' },
              { value: 60, label: '60 fps' },
            ]}
            onChange={(fps) => onOptionsChange({ ...options, fps })}
            disabled={locked}
          />
        </div>
        <div className="option-block">
          <div className="option-label">音频</div>
          <div className="toggle-grid">
            <ToggleCard
              icon={<VolumeIcon size={18} />}
              label="系统声音"
              checked={options.system_audio}
              onChange={(system_audio) => onOptionsChange({ ...options, system_audio })}
              disabled={locked}
            />
            <ToggleCard
              icon={<MicIcon size={18} />}
              label="麦克风"
              checked={options.microphone}
              onChange={(microphone) => onOptionsChange({ ...options, microphone })}
              disabled={locked}
            />
          </div>
        </div>
        <div className="option-row">
          <div className="option-label with-icon">
            <CursorIcon size={17} />
            鼠标指针
          </div>
          <Switch
            checked={options.show_cursor}
            onChange={(show_cursor) => onOptionsChange({ ...options, show_cursor })}
            disabled={locked}
            label="显示鼠标指针"
          />
        </div>
      </section>

      {status.active ? (
        <RecordingBar status={status} busy={busy} onTogglePause={onTogglePause} onStop={onStop} />
      ) : (
        <button type="button" className="record-button" onClick={onStart} disabled={starting}>
          <RecordIcon size={22} />
          开始录制
        </button>
      )}

      <section className="history-section">
        <div className="section-head">
          <h2>最近录制</h2>
          <span className="count-badge">{recordings.length}</span>
        </div>
        <HistoryList
          recordings={recordings}
          onOpen={onOpenRecording}
          onReveal={onRevealRecording}
          onDelete={onDeleteRecording}
        />
      </section>
    </div>
  )
}
