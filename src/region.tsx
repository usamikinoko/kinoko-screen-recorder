import { useEffect, useState, type PointerEvent } from 'react'
import { createRoot } from 'react-dom/client'
import { api } from './lib/api'
import { applyAppearance } from './lib/theme'
import './region.css'

interface Rect {
  x: number
  y: number
  w: number
  h: number
}

function normalize(x1: number, y1: number, x2: number, y2: number): Rect {
  return {
    x: Math.min(x1, x2),
    y: Math.min(y1, y2),
    w: Math.abs(x2 - x1),
    h: Math.abs(y2 - y1),
  }
}

function RegionSelector() {
  const [start, setStart] = useState<{ x: number; y: number } | null>(null)
  const [rect, setRect] = useState<Rect | null>(null)
  const [pointer, setPointer] = useState<{ x: number; y: number } | null>(null)
  const [submitting, setSubmitting] = useState(false)

  useEffect(() => {
    api
      .getConfig()
      .then((config) => applyAppearance(config.settings))
      .catch(() => {})
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        api.cancelRegionSelection().catch(() => {})
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  const cancel = () => {
    api.cancelRegionSelection().catch(() => {})
  }

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0 || submitting) return
    event.currentTarget.setPointerCapture(event.pointerId)
    setStart({ x: event.clientX, y: event.clientY })
    setRect({ x: event.clientX, y: event.clientY, w: 0, h: 0 })
    setPointer({ x: event.clientX, y: event.clientY })
  }

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    setPointer({ x: event.clientX, y: event.clientY })
    if (!start) return
    setRect(normalize(start.x, start.y, event.clientX, event.clientY))
  }

  const onPointerUp = async (event: PointerEvent<HTMLDivElement>) => {
    if (!start || submitting) return
    const current = normalize(start.x, start.y, event.clientX, event.clientY)
    setStart(null)
    setRect(current)
    const dpr = window.devicePixelRatio || 1
    const maxW = Math.round(window.innerWidth * dpr)
    const maxH = Math.round(window.innerHeight * dpr)
    const x = Math.max(0, Math.min(maxW, Math.round(current.x * dpr)))
    const y = Math.max(0, Math.min(maxH, Math.round(current.y * dpr)))
    const width = Math.max(0, Math.min(maxW - x, Math.round(current.w * dpr)))
    const height = Math.max(0, Math.min(maxH - y, Math.round(current.h * dpr)))
    if (width < 8 || height < 8) {
      setRect(null)
      return
    }
    setSubmitting(true)
    try {
      await api.completeRegionSelection(x, y, width, height)
    } catch {
      setSubmitting(false)
      setRect(null)
    }
  }

  const dpr = window.devicePixelRatio || 1
  const active = rect && rect.w > 0 && rect.h > 0
  const label = active ? `${Math.round(rect.w * dpr)} × ${Math.round(rect.h * dpr)}` : null
  const crossX = pointer?.x ?? window.innerWidth / 2
  const crossY = pointer?.y ?? window.innerHeight / 2

  return (
    <div
      className={`region-root ${start ? 'dragging' : ''}`}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerLeave={() => setPointer(null)}
      onContextMenu={(event) => {
        event.preventDefault()
        cancel()
      }}
    >
      {!active && <div className="region-dim" />}
      {!active && (
        <>
          <div className="region-crosshair-h" style={{ top: crossY }} />
          <div className="region-crosshair-v" style={{ left: crossX }} />
        </>
      )}
      {active && (
        <div
          className="region-selection"
          style={{ left: rect.x, top: rect.y, width: rect.w, height: rect.h }}
        >
          {label && (
            <span
              className="region-label"
              style={rect.y < 34 ? { top: 6, left: 6 } : { top: -26 }}
            >
              {label}
            </span>
          )}
        </div>
      )}
    </div>
  )
}

createRoot(document.getElementById('root')!).render(<RegionSelector />)
