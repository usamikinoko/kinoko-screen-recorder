import { useEffect, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { api, events } from './api'
import type { FinishedPayload, RecorderStatus } from './types'

const idle: RecorderStatus = { active: false, paused: false, elapsed_ms: 0 }

export function useRecorderStatus(intervalMs = 300) {
  const [status, setStatus] = useState<RecorderStatus>(idle)

  useEffect(() => {
    let alive = true
    const refresh = async () => {
      try {
        const next = await api.status()
        if (alive) setStatus(next)
      } catch {
        // ignore transient errors while the backend is starting
      }
    }
    refresh()
    const timer = window.setInterval(refresh, intervalMs)
    const unsubs = [
      listen<RecorderStatus>(events.state, (e) => setStatus(e.payload)),
      listen<RecorderStatus>(events.started, (e) => setStatus(e.payload)),
      listen<FinishedPayload>(events.finished, () => setStatus(idle)),
    ]
    return () => {
      alive = false
      window.clearInterval(timer)
      unsubs.forEach((p) => p.then((fn) => fn()))
    }
  }, [intervalMs])

  return [status, setStatus] as const
}
