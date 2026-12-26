import { useEffect, useState } from 'react'
import { api } from '../../lib/api'
import { formatMemory } from '../../lib/format'
import { GitHubIcon } from './Icons'

const GITHUB_URL = 'https://github.com/usamikinoko/kinoko-screen-recorder'

export function StatusBar({ memoryPollMs }: { memoryPollMs: number }) {
  const [memory, setMemory] = useState<number | null>(null)

  useEffect(() => {
    let alive = true
    const poll = async () => {
      if (document.hidden) return
      try {
        const bytes = await api.getProcessMemory()
        if (alive) setMemory(bytes)
      } catch {
        // ignore transient errors
      }
    }
    poll()
    const timer = window.setInterval(poll, Math.max(500, memoryPollMs))
    const onVisibility = () => {
      if (!document.hidden) poll()
    }
    document.addEventListener('visibilitychange', onVisibility)
    return () => {
      alive = false
      window.clearInterval(timer)
      document.removeEventListener('visibilitychange', onVisibility)
    }
  }, [memoryPollMs])

  return (
    <footer className="statusbar">
      <span className="statusbar-left">Kinoko Screen Recorder</span>
      <div className="statusbar-right">
        <span className="statusbar-memory" title="当前应用内存占用">
          内存 {memory === null ? '—' : formatMemory(memory)}
        </span>
        <button
          type="button"
          className="github-btn"
          title="GitHub 仓库"
          aria-label="GitHub 仓库"
          onClick={() => {
            api.openUrl(GITHUB_URL).catch(() => {})
          }}
        >
          <GitHubIcon size={11} />
        </button>
      </div>
    </footer>
  )
}
