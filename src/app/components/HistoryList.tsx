import { useState } from 'react'
import type { Recording } from '../../lib/types'
import { formatBytes, formatClock, formatDate } from '../../lib/format'
import { FilmIcon, FolderOpenIcon, PlayIcon, TrashIcon } from './Icons'

interface HistoryListProps {
  recordings: Recording[]
  onOpen: (id: string) => void
  onReveal: (id: string) => void
  onDelete: (id: string) => void
}

export function HistoryList({ recordings, onOpen, onReveal, onDelete }: HistoryListProps) {
  const [confirmId, setConfirmId] = useState<string | null>(null)

  if (recordings.length === 0) {
    return (
      <div className="empty-state">
        <div className="empty-icon">
          <FilmIcon size={26} />
        </div>
        <div className="empty-title">暂无录制</div>
      </div>
    )
  }

  return (
    <div className="history-list">
      {recordings.map((recording) => (
        <div className="history-item" key={recording.id}>
          <div className="history-icon">
            <FilmIcon size={20} />
          </div>
          <div className="history-main">
            <div className="history-name" title={recording.name}>
              {recording.name}
            </div>
            <div className="history-meta">
              <span>{formatDate(recording.created_at)}</span>
              <span className="dot-sep" />
              <span>{formatClock(recording.duration_ms, false)}</span>
              <span className="dot-sep" />
              <span>
                {recording.width}×{recording.height}
              </span>
              <span className="dot-sep" />
              <span>{recording.fps} fps</span>
              <span className="dot-sep" />
              <span>{formatBytes(recording.size)}</span>
              {recording.has_audio && (
                <>
                  <span className="dot-sep" />
                  <span>音频</span>
                </>
              )}
            </div>
          </div>
          <div className="history-actions">
            {confirmId === recording.id ? (
              <>
                <button type="button" className="btn ghost small" onClick={() => setConfirmId(null)}>
                  取消
                </button>
                <button
                  type="button"
                  className="btn danger small"
                  onClick={() => {
                    setConfirmId(null)
                    onDelete(recording.id)
                  }}
                >
                  删除
                </button>
              </>
            ) : (
              <>
                <button type="button" className="btn secondary small" onClick={() => onOpen(recording.id)}>
                  <PlayIcon size={14} />
                  播放
                </button>
                <button
                  type="button"
                  className="icon-btn"
                  title="在文件夹中显示"
                  aria-label="在文件夹中显示"
                  onClick={() => onReveal(recording.id)}
                >
                  <FolderOpenIcon size={17} />
                </button>
                <button
                  type="button"
                  className="icon-btn danger"
                  title="删除"
                  aria-label="删除"
                  onClick={() => setConfirmId(recording.id)}
                >
                  <TrashIcon size={17} />
                </button>
              </>
            )}
          </div>
        </div>
      ))}
    </div>
  )
}
