import { useEffect, useRef, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { api, events } from '../lib/api'
import { errorMessage } from '../lib/format'
import { useRecorderStatus } from '../lib/useRecorder'
import type { AppConfig, FinishedPayload, Page, Recording } from '../lib/types'
import { CountdownOverlay } from './components/CountdownOverlay'
import { RecordPage } from './components/RecordPage'
import { SettingsPage } from './components/SettingsPage'
import { Sidebar } from './components/Sidebar'

const sleep = (ms: number) => new Promise((resolve) => window.setTimeout(resolve, ms))

export default function App() {
  const [config, setConfig] = useState<AppConfig | null>(null)
  const [recordings, setRecordings] = useState<Recording[]>([])
  const [page, setPage] = useState<Page>('record')
  const [status, setStatus] = useRecorderStatus(300)
  const [countdown, setCountdown] = useState<number | null>(null)
  const [starting, setStarting] = useState(false)
  const [busy, setBusy] = useState(false)
  const [toast, setToast] = useState<string | null>(null)
  const configRef = useRef<AppConfig | null>(null)
  const saveTimer = useRef<number | undefined>(undefined)
  const cancelRef = useRef(false)

  useEffect(() => {
    api
      .getConfig()
      .then((next) => {
        configRef.current = next
        setConfig(next)
      })
      .catch((e) => setToast(errorMessage(e)))
    api.listRecordings().then(setRecordings).catch(() => {})
  }, [])

  useEffect(() => {
    const unlisten = listen<FinishedPayload>(events.finished, (e) => {
      const { recording, error } = e.payload
      if (recording) {
        setRecordings((prev) => [recording, ...prev.filter((r) => r.id !== recording.id)])
      }
      if (error) setToast(error)
    })
    return () => {
      unlisten.then((fn) => fn())
    }
  }, [])

  useEffect(() => {
    if (!toast) return
    const timer = window.setTimeout(() => setToast(null), 3600)
    return () => window.clearTimeout(timer)
  }, [toast])

  useEffect(() => {
    return () => window.clearTimeout(saveTimer.current)
  }, [])

  const scheduleSave = (next: AppConfig) => {
    window.clearTimeout(saveTimer.current)
    saveTimer.current = window.setTimeout(async () => {
      try {
        const saved = await api.updateConfig(next)
        if (configRef.current === next) {
          configRef.current = saved
          setConfig(saved)
        }
      } catch (e) {
        setToast(errorMessage(e))
      }
    }, 120)
  }

  const applyConfig = (updater: (current: AppConfig) => AppConfig) => {
    const current = configRef.current
    if (!current) return
    const next = updater(current)
    configRef.current = next
    setConfig(next)
    scheduleSave(next)
  }

  const beginRecording = async () => {
    if (!configRef.current || starting) return
    setStarting(true)
    cancelRef.current = false
    try {
      for (let n = 3; n >= 1; n -= 1) {
        if (cancelRef.current) return
        setCountdown(n)
        await sleep(1000)
      }
      if (cancelRef.current) return
      setCountdown(null)
      const next = await api.startRecording(configRef.current.options)
      setStatus(next)
    } catch (e) {
      setToast(errorMessage(e))
    } finally {
      setCountdown(null)
      setStarting(false)
    }
  }

  const cancelCountdown = () => {
    cancelRef.current = true
    setCountdown(null)
  }

  const togglePause = async () => {
    if (busy) return
    setBusy(true)
    try {
      const next = await api.setPaused(!status.paused)
      setStatus(next)
    } catch (e) {
      setToast(errorMessage(e))
    } finally {
      setBusy(false)
    }
  }

  const stopRecording = async () => {
    if (busy) return
    setBusy(true)
    try {
      const payload = await api.stopRecording()
      if (payload.recording) {
        setRecordings((prev) => [
          payload.recording!,
          ...prev.filter((r) => r.id !== payload.recording!.id),
        ])
      }
      if (payload.error) setToast(payload.error)
    } catch (e) {
      setToast(errorMessage(e))
    } finally {
      setBusy(false)
    }
  }

  const openRecording = (id: string) => {
    api.openRecording(id).catch((e) => setToast(errorMessage(e)))
  }

  const revealRecording = (id: string) => {
    api.revealRecording(id).catch((e) => setToast(errorMessage(e)))
  }

  const deleteRecording = async (id: string) => {
    try {
      await api.deleteRecording(id)
      setRecordings((prev) => prev.filter((r) => r.id !== id))
    } catch (e) {
      setToast(errorMessage(e))
    }
  }

  const openSaveDir = () => {
    api.openSaveDir().catch((e) => setToast(errorMessage(e)))
  }

  const chooseDir = async () => {
    const current = configRef.current
    if (!current) return
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: current.settings.save_dir,
      })
      if (typeof selected === 'string') {
        applyConfig((c) => ({ ...c, settings: { ...c.settings, save_dir: selected } }))
      }
    } catch (e) {
      setToast(errorMessage(e))
    }
  }

  if (!config) {
    return (
      <div className="loading-screen">
        <img src="/favicon.svg" alt="" />
      </div>
    )
  }

  return (
    <div className="app-shell">
      <Sidebar page={page} onNavigate={setPage} onOpenSaveDir={openSaveDir} />
      <main className="content">
        {page === 'record' ? (
          <RecordPage
            options={config.options}
            status={status}
            recordings={recordings}
            starting={starting}
            busy={busy}
            onOptionsChange={(options) => applyConfig((c) => ({ ...c, options }))}
            onStart={beginRecording}
            onTogglePause={togglePause}
            onStop={stopRecording}
            onOpenRecording={openRecording}
            onRevealRecording={revealRecording}
            onDeleteRecording={deleteRecording}
          />
        ) : (
          <SettingsPage
            config={config}
            onChange={applyConfig}
            onOpenSaveDir={openSaveDir}
            onChooseDir={chooseDir}
          />
        )}
      </main>
      {countdown !== null && <CountdownOverlay value={countdown} onCancel={cancelCountdown} />}
      {toast && (
        <div className="toast" role="status">
          {toast}
        </div>
      )}
    </div>
  )
}
