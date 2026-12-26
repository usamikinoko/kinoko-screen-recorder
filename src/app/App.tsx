import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { App as AntApp, ConfigProvider } from 'antd'
import zhCN from 'antd/locale/zh_CN'
import { api, events } from '../lib/api'
import { errorMessage } from '../lib/format'
import { applyAppearance, buildAntdTheme, type Appearance } from '../lib/theme'
import { useRecorderStatus } from '../lib/useRecorder'
import type {
  AppConfig,
  FinishedPayload,
  Page,
  PrimaryDisplay,
  Recording,
  RegionSelectedPayload,
  Settings,
} from '../lib/types'
import { CountdownOverlay } from './components/CountdownOverlay'
import { RecordPage } from './components/RecordPage'
import { SettingsPage } from './components/SettingsPage'
import { Sidebar } from './components/Sidebar'
import { StatusBar } from './components/StatusBar'
import { TitleBar } from './components/TitleBar'

const sleep = (ms: number) => new Promise((resolve) => window.setTimeout(resolve, ms))

const defaultAppearance: Appearance = { theme: 'light', primary_color: 'red' }

export default function App() {
  const [appearance, setAppearance] = useState<Appearance>(defaultAppearance)

  useEffect(() => {
    applyAppearance(appearance)
  }, [appearance])

  const theme = useMemo(() => buildAntdTheme(appearance), [appearance])
  const handleAppearance = useCallback((settings: Settings) => {
    setAppearance((prev) =>
      prev.theme === settings.theme && prev.primary_color === settings.primary_color
        ? prev
        : { theme: settings.theme, primary_color: settings.primary_color },
    )
  }, [])

  return (
    <ConfigProvider locale={zhCN} theme={theme}>
      <AntApp>
        <Workspace onAppearance={handleAppearance} />
      </AntApp>
    </ConfigProvider>
  )
}

function Workspace({ onAppearance }: { onAppearance: (settings: Settings) => void }) {
  const { message } = AntApp.useApp()
  const [config, setConfig] = useState<AppConfig | null>(null)
  const [recordings, setRecordings] = useState<Recording[]>([])
  const [display, setDisplay] = useState<PrimaryDisplay | null>(null)
  const [page, setPage] = useState<Page>('record')
  const [status, setStatus] = useRecorderStatus(500)
  const [countdown, setCountdown] = useState<number | null>(null)
  const [starting, setStarting] = useState(false)
  const [busy, setBusy] = useState(false)
  const configRef = useRef<AppConfig | null>(null)
  const saveTimer = useRef<number | undefined>(undefined)
  const cancelRef = useRef(false)
  const beginRef = useRef<() => void>(() => {})

  useEffect(() => {
    api
      .getConfig()
      .then((next) => {
        configRef.current = next
        setConfig(next)
      })
      .catch((e) => message.error(errorMessage(e)))
    api.listRecordings().then(setRecordings).catch(() => {})
    api.getPrimaryDisplay().then(setDisplay).catch(() => {})
  }, [message])

  useEffect(() => {
    if (config) onAppearance(config.settings)
  }, [config, onAppearance])

  useEffect(() => {
    const unlistenFinished = listen<FinishedPayload>(events.finished, (e) => {
      const { recording, error } = e.payload
      if (recording) {
        setRecordings((prev) => [recording, ...prev.filter((r) => r.id !== recording.id)])
        message.success('录制已保存')
      }
      if (error) message.error(error)
    })
    const unlistenRegion = listen<RegionSelectedPayload>(events.regionSelected, (e) => {
      applyConfig((c) => ({
        ...c,
        options: { ...c.options, mode: 'region', region: e.payload.region },
      }))
      setPage('record')
    })
    const unlistenHotkey = listen(events.hotkeyStart, () => {
      beginRef.current()
    })
    return () => {
      unlistenFinished.then((fn) => fn())
      unlistenRegion.then((fn) => fn())
      unlistenHotkey.then((fn) => fn())
    }
  }, [message])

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
        message.error(errorMessage(e))
        try {
          const current = await api.getConfig()
          configRef.current = current
          setConfig(current)
        } catch {
          // keep optimistic state if reload fails
        }
      }
    }, 160)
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
    setPage('record')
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
      message.error(errorMessage(e))
    } finally {
      setCountdown(null)
      setStarting(false)
    }
  }
  beginRef.current = beginRecording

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
      message.error(errorMessage(e))
    } finally {
      setBusy(false)
    }
  }

  const stopRecording = async () => {
    if (busy) return
    setBusy(true)
    try {
      await api.stopRecording()
    } catch (e) {
      message.error(errorMessage(e))
    } finally {
      setBusy(false)
    }
  }

  const openRecording = (id: string) => {
    api.openRecording(id).catch((e) => message.error(errorMessage(e)))
  }

  const revealRecording = (id: string) => {
    api.revealRecording(id).catch((e) => message.error(errorMessage(e)))
  }

  const deleteRecording = async (id: string) => {
    try {
      await api.deleteRecording(id)
      setRecordings((prev) => prev.filter((r) => r.id !== id))
    } catch (e) {
      message.error(errorMessage(e))
    }
  }

  const openSaveDir = () => {
    api.openSaveDir().catch((e) => message.error(errorMessage(e)))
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
      message.error(errorMessage(e))
    }
  }

  const beginRegionSelection = () => {
    api.beginRegionSelection().catch((e) => message.error(errorMessage(e)))
  }

  const resetBubblePosition = async () => {
    try {
      const saved = await api.resetBubblePosition()
      configRef.current = saved
      setConfig(saved)
    } catch (e) {
      message.error(errorMessage(e))
    }
  }

  if (!config) {
    return (
      <div className="app-frame">
        <TitleBar />
        <div className="app-shell loading-shell">
          <div className="loading-screen">
            <img src="/favicon.svg" alt="" />
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="app-frame">
      <TitleBar />
      <div className="app-shell">
        <Sidebar page={page} onNavigate={setPage} onOpenSaveDir={openSaveDir} />
        <main className="content">
          {page === 'record' ? (
            <RecordPage
              options={config.options}
              status={status}
              recordings={recordings}
              display={display}
              starting={starting}
              busy={busy}
              onOptionsChange={(options) => applyConfig((c) => ({ ...c, options }))}
              onBeginRegionSelection={beginRegionSelection}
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
              onResetBubblePosition={resetBubblePosition}
            />
          )}
        </main>
      </div>
      <StatusBar memoryPollMs={config.settings.memory_poll_ms} />
      {countdown !== null && <CountdownOverlay value={countdown} onCancel={cancelCountdown} />}
    </div>
  )
}
