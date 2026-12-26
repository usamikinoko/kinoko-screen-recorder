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
      <nav className="nav">
        <button
          type="button"
          className={page === 'record' ? 'active' : ''}
          onClick={() => onNavigate('record')}
        >
          <RecordIcon size={16} />
          录制
        </button>
        <button
          type="button"
          className={page === 'settings' ? 'active' : ''}
          onClick={() => onNavigate('settings')}
        >
          <SettingsIcon size={16} />
          设置
        </button>
      </nav>
      <button type="button" className="sidebar-foot" onClick={onOpenSaveDir}>
        <FolderOpenIcon size={15} />
        打开保存位置
      </button>
    </aside>
  )
}
