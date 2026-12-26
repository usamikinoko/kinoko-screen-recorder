import { Button, Popconfirm, Tooltip } from 'antd'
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
  if (recordings.length === 0) {
    return (
      <div className="empty-state">
        <div className="empty-icon">
          <FilmIcon size={22} />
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
            <FilmIcon size={18} />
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
            <Button
              size="small"
              type="text"
              icon={<PlayIcon size={13} />}
              onClick={() => onOpen(recording.id)}
            >
              播放
            </Button>
            <Tooltip title="在文件夹中显示">
              <Button
                size="small"
                type="text"
                icon={<FolderOpenIcon size={15} />}
                onClick={() => onReveal(recording.id)}
                aria-label="在文件夹中显示"
              />
            </Tooltip>
            <Popconfirm
              title="删除这条录制？"
              okText="删除"
              cancelText="取消"
              okButtonProps={{ danger: true }}
              onConfirm={() => onDelete(recording.id)}
            >
              <Button
                size="small"
                type="text"
                className="danger-icon-btn"
                icon={<TrashIcon size={15} />}
                aria-label="删除"
              />
            </Popconfirm>
          </div>
        </div>
      ))}
    </div>
  )
}
