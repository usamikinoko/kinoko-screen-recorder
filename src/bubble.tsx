import { useEffect, useState, type CSSProperties, type PointerEvent } from 'react'
import { createRoot } from 'react-dom/client'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { listen } from '@tauri-apps/api/event'
import { api, events } from './lib/api'
import { formatClock } from './lib/format'
import { applyAppearance } from './lib/theme'
import { useRecorderStatus } from './lib/useRecorder'
import type { BubbleOpenPayload, Settings } from './lib/types'
import { BUBBLE_DIAMETERS } from './lib/types'
import { PauseIcon, PlayIcon, StopIcon } from './app/components/Icons'
import './bubble.css'

function Bubble() {
  const [settings, setSettings] = useState<Settings | null>(null)
  const [status, setStatus] = useRecorderStatus(500)
  const [busy, setBusy] = useState(false)
  const [dragging, setDragging] = useState(false)

  useEffect(() => {
    let alive = true
    api
      .getConfig()
      .then((config) => {
        if (alive) setSettings(config.settings)
      })
      .catch(() => {})
    const unlisten = listen<BubbleOpenPayload>(events.bubbleOpen, (e) => {
      setSettings(e.payload.settings)
      setStatus(e.payload.status)
      setBusy(false)
    })
    return () => {
      alive = false
      unlisten.then((fn) => fn())
    }
  }, [setStatus])

  const diameter = BUBBLE_DIAMETERS[settings?.bubble_size ?? 'medium']
  const opacity = settings?.bubble_opacity ?? 0.92
  const showTimer = settings?.bubble_show_timer ?? true
  const primaryColor = settings?.primary_color ?? 'red'

  useEffect(() => {
    applyAppearance({ theme: 'dark', primary_color: primaryColor })
  }, [primaryColor])

  const togglePause = async () => {
    if (busy) return
    setBusy(true)
    try {
      const next = await api.setPaused(!status.paused)
      setStatus(next)
    } catch {
      // ignore transient errors
    } finally {
      setBusy(false)
    }
  }

  const stop = async () => {
    if (busy) return
    setBusy(true)
    try {
      await api.stopRecording()
    } catch {
      // ignore transient errors
    } finally {
      setBusy(false)
    }
  }

  const startDrag = async (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return
    if ((event.target as HTMLElement).closest('button')) return
    setDragging(true)
    try {
      const win = getCurrentWindow()
      await win.startDragging()
      await new Promise((resolve) => window.setTimeout(resolve, 60))
      const position = await win.outerPosition()
      await api.saveBubblePosition(Math.round(position.x), Math.round(position.y))
    } catch {
      // ignore failed drag
    } finally {
      setDragging(false)
    }
  }

  return (
    <div
      className="bubble-root"
      style={{ '--d': `${diameter}px`, '--opacity': opacity } as CSSProperties}
    >
      <div
        className={`bubble-circle ${status.paused ? 'paused' : ''} ${dragging ? 'dragging' : ''}`}
        onPointerDown={startDrag}
      >
        <div className="bubble-head">
          <span className="bubble-dot" />
          {showTimer && (
            <span className="bubble-time">{formatClock(status.elapsed_ms, false)}</span>
          )}
        </div>
        <div className="bubble-actions">
          <button
            type="button"
            className="bubble-btn"
            onClick={togglePause}
            disabled={busy}
            title={status.paused ? '继续' : '暂停'}
            aria-label={status.paused ? '继续' : '暂停'}
          >
            {status.paused ? <PlayIcon size={18} /> : <PauseIcon size={18} />}
          </button>
          <button
            type="button"
            className="bubble-btn stop"
            onClick={stop}
            disabled={busy}
            title="停止"
            aria-label="停止"
          >
            <StopIcon size={18} />
          </button>
        </div>
      </div>
    </div>
  )
}

createRoot(document.getElementById('root')!).render(<Bubble />)
