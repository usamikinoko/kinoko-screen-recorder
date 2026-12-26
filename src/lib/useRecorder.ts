import { useEffect, useRef, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { api, events } from './api'
import type { FinishedPayload, RecorderStatus } from './types'

const idle: RecorderStatus = { active: false, paused: false, elapsed_ms: 0 }

export function useRecorderStatus(pollMs = 500) {
  const [status, setStatus] = useState<RecorderStatus>(idle)
  const activeRef = useRef(false)
  activeRef.current = status.active

  useEffect(() => {
    let alive = true
    const refresh = async (force = false) => {
      try {
        const next = await api.status()
        if (alive && (force || next.active || activeRef.current)) setStatus(next)
      } catch {
        // backend may still be starting
      }
    }
    refresh(true)
    const unsubs = [
      listen<RecorderStatus>(events.state, (e) => setStatus(e.payload)),
      listen<RecorderStatus>(events.started, (e) => setStatus(e.payload)),
      listen<FinishedPayload>(events.finished, () => setStatus(idle)),
    ]
    return () => {
      alive = false
      unsubs.forEach((p) => p.then((fn) => fn()))
    }
  }, [])

  useEffect(() => {
    if (!status.active) return
    const timer = window.setInterval(async () => {
      try {
        const next = await api.status()
        setStatus(next)
      } catch {
        // ignore
      }
    }, pollMs)
    return () => window.clearInterval(timer)
  }, [status.active, pollMs])

  return [status, setStatus] as const
}
