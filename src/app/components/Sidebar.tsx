import type { Page } from '../../lib/types'
import { FolderOpenIcon, RecordIcon, SettingsIcon } from './Icons'

interface SidebarProps {
  page: Page
  onNavigate: (page: Page) => void
  onOpenSaveDir: () => void
}

export function Sidebar({ page, onNavigate, onOpenSaveDir }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <img src="/favicon.svg" alt="" className="brand-mark" />
        <div>
          <div className="brand-name">Light Screen</div>
          <div className="brand-sub">屏幕录制</div>
        </div>
      </div>
      <nav className="nav">
        <button
          type="button"
          className={page === 'record' ? 'active' : ''}
          onClick={() => onNavigate('record')}
        >
          <RecordIcon size={17} />
          录制
        </button>
        <button
          type="button"
          className={page === 'settings' ? 'active' : ''}
          onClick={() => onNavigate('settings')}
        >
          <SettingsIcon size={17} />
          设置
        </button>
      </nav>
      <div className="sidebar-foot">
        <button type="button" className="ghost-btn" onClick={onOpenSaveDir}>
          <FolderOpenIcon size={16} />
          打开保存位置
        </button>
      </div>
    </aside>
  )
}
