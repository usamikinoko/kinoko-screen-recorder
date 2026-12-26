import { useEffect, useState, type MouseEvent } from 'react'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { CloseIcon, MaximizeIcon, MinimizeIcon, RestoreIcon } from './Icons'

export function TitleBar() {
  const [maximized, setMaximized] = useState(false)

  useEffect(() => {
    const win = getCurrentWindow()
    let alive = true
    const sync = () => {
      win.isMaximized().then((value) => {
        if (alive) setMaximized(value)
      })
    }
    sync()
    const unlisten = win.onResized(sync)
    return () => {
      alive = false
      unlisten.then((fn) => fn()).catch(() => {})
    }
  }, [])

  const startDrag = (event: MouseEvent<HTMLDivElement>) => {
    if (event.button !== 0 || (event.target as HTMLElement).closest('button')) return
    getCurrentWindow().startDragging().catch(() => {})
  }

  const toggleMaximize = (event: MouseEvent<HTMLElement>) => {
    if ((event.target as HTMLElement).closest('button')) return
    getCurrentWindow().toggleMaximize().catch(() => {})
  }

  return (
    <header className="titlebar" onMouseDown={startDrag} onDoubleClick={toggleMaximize}>
      <div className="titlebar-brand">
        <img src="/favicon.svg" alt="" className="titlebar-logo" />
        <span>Kinoko Screen Recorder</span>
      </div>
      <div className="titlebar-drag" />
      <div className="titlebar-controls">
        <button
          type="button"
          className="titlebar-btn"
          onClick={() => getCurrentWindow().minimize().catch(() => {})}
          aria-label="最小化"
          title="最小化"
        >
          <MinimizeIcon size={15} />
        </button>
        <button
          type="button"
          className="titlebar-btn"
          onClick={toggleMaximize}
          aria-label={maximized ? '还原' : '最大化'}
          title={maximized ? '还原' : '最大化'}
        >
          {maximized ? <RestoreIcon size={14} /> : <MaximizeIcon size={14} />}
        </button>
        <button
          type="button"
          className="titlebar-btn close"
          onClick={() => getCurrentWindow().close().catch(() => {})}
          aria-label="关闭"
          title="关闭"
        >
          <CloseIcon size={15} />
        </button>
      </div>
    </header>
  )
}
