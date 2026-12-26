import { useEffect, useState, type CSSProperties } from 'react'
import { createRoot } from 'react-dom/client'
import { listen } from '@tauri-apps/api/event'
import { api, events } from './lib/api'
import { errorMessage, formatClock } from './lib/format'
import type { BubbleOpenPayload, RecorderStatus, Settings } from './lib/types'
import { BUBBLE_DIAMETERS } from './lib/types'
import { PauseIcon, PlayIcon, StopIcon } from './app/components/Icons'
import './bubble.css'

function Bubble() {
  const [settings, setSettings] = useState<Settings | null>(null)
  const [status, setStatus] = useState<RecorderStatus>({ active: false, paused: false, elapsed_ms: 0 })
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    let alive = true
    api
      .getConfig()
      .then((config) => {
        if (alive) setSettings(config.settings)
      })
      .catch(() => {})
    const refresh = async () => {
      try {
        const next = await api.status()
        if (alive) setStatus(next)
      } catch {
        // ignore
      }
    }
    refresh()
    const timer = window.setInterval(refresh, 250)
    const unsubs = [
      listen<BubbleOpenPayload>(events.bubbleOpen, (e) => {
        setSettings(e.payload.settings)
        setStatus(e.payload.status)
        setBusy(false)
      }),
      listen<RecorderStatus>(events.state, (e) => setStatus(e.payload)),
    ]
    return () => {
      alive = false
      window.clearInterval(timer)
      unsubs.forEach((p) => p.then((fn) => fn()))
    }
  }, [])

  const diameter = BUBBLE_DIAMETERS[settings?.bubble_size ?? 'medium']
  const opacity = settings?.bubble_opacity ?? 0.92
  const showTimer = settings?.bubble_show_timer ?? true

  const togglePause = async () => {
    if (busy) return
    setBusy(true)
    try {
      const next = await api.setPaused(!status.paused)
      setStatus(next)
    } catch (e) {
      console.error(errorMessage(e))
    } finally {
      setBusy(false)
    }
  }

  const stop = async () => {
    if (busy) return
    setBusy(true)
    try {
      await api.stopRecording()
    } catch (e) {
      console.error(errorMessage(e))
      setBusy(false)
    }
  }

  return (
    <div
      className="bubble-root"
      style={{ '--d': `${diameter}px`, '--opacity': opacity } as CSSProperties}
    >
      <div className={`bubble-circle ${status.paused ? 'paused' : ''}`}>
        <div className="bubble-head">
          <span className="bubble-dot" />
          {showTimer && <span className="bubble-time">{formatClock(status.elapsed_ms, false)}</span>}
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
