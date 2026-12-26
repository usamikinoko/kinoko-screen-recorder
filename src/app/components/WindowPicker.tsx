import { useEffect, useMemo, useState } from 'react'
import { Button, Input, Modal } from 'antd'
import { api } from '../../lib/api'
import { errorMessage } from '../../lib/format'
import type { WindowInfo } from '../../lib/types'
import { CheckIcon, RefreshIcon, WindowIcon } from './Icons'

interface WindowPickerProps {
  open: boolean
  selectedId: number | null
  onClose: () => void
  onSelect: (window: WindowInfo) => void
}

export function WindowPicker({ open, selectedId, onClose, onSelect }: WindowPickerProps) {
  const [windows, setWindows] = useState<WindowInfo[]>([])
  const [query, setQuery] = useState('')
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = async () => {
    setLoading(true)
    setError(null)
    try {
      setWindows(await api.listWindows())
    } catch (e) {
      setError(errorMessage(e))
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    if (!open) return
    setQuery('')
    load()
  }, [open])

  const filtered = useMemo(() => {
    const keyword = query.trim().toLowerCase()
    if (!keyword) return windows
    return windows.filter(
      (item) =>
        item.title.toLowerCase().includes(keyword) ||
        item.process.toLowerCase().includes(keyword),
    )
  }, [windows, query])

  return (
    <Modal
      open={open}
      onCancel={onClose}
      centered
      width={520}
      title="选择录制窗口"
      footer={
        <Button onClick={onClose}>取消</Button>
      }
    >
      <div className="picker-toolbar">
        <Input
          allowClear
          autoFocus
          size="small"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="搜索窗口"
        />
        <Button
          size="small"
          type="text"
          loading={loading}
          onClick={load}
          icon={<RefreshIcon size={14} />}
        >
          刷新
        </Button>
      </div>
      <div className={`window-picker-list ${loading ? 'is-loading' : ''}`}>
        {error && <div className="picker-empty">{error}</div>}
        {!error && !loading && filtered.length === 0 && (
          <div className="picker-empty">{windows.length === 0 ? '没有可录制的窗口' : '没有匹配的窗口'}</div>
        )}
        {loading && windows.length === 0 && <div className="picker-empty">正在读取窗口…</div>}
        {filtered.map((item) => (
          <button
            key={item.id}
            type="button"
            className={`window-option ${item.id === selectedId ? 'active' : ''}`}
            onClick={() => onSelect(item)}
          >
            <span className="window-option-icon">
              <WindowIcon size={17} />
            </span>
            <span className="window-option-main">
              <span className="window-option-title">{item.title}</span>
              <span className="window-option-meta">
                {item.process} · {item.width}×{item.height}
              </span>
            </span>
            {item.id === selectedId && (
              <span className="window-option-check">
                <CheckIcon size={15} />
              </span>
            )}
          </button>
        ))}
      </div>
    </Modal>
  )
}
