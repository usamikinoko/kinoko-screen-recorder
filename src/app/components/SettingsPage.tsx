import type { AppConfig } from '../../lib/types'
import { CornerPicker } from './CornerPicker'
import { FolderIcon, FolderOpenIcon } from './Icons'
import { Segmented } from './Segmented'
import { Switch } from './Switch'

interface SettingsPageProps {
  config: AppConfig
  onChange: (updater: (config: AppConfig) => AppConfig) => void
  onOpenSaveDir: () => void
  onChooseDir: () => void
}

export function SettingsPage({ config, onChange, onOpenSaveDir, onChooseDir }: SettingsPageProps) {
  const { settings } = config
  const opacityPercent = Math.round(settings.bubble_opacity * 100)

  return (
    <div className="page">
      <div className="page-head">
        <h1>设置</h1>
      </div>

      <section className="settings-section">
        <h2>保存位置</h2>
        <div className="card settings-card">
          <div className="path-row">
            <div className="path-box" title={settings.save_dir}>
              {settings.save_dir}
            </div>
            <button type="button" className="btn secondary" onClick={onChooseDir}>
              <FolderIcon size={16} />
              更改
            </button>
            <button type="button" className="btn secondary" onClick={onOpenSaveDir}>
              <FolderOpenIcon size={16} />
              打开
            </button>
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>悬浮球</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">位置</div>
            <CornerPicker
              value={settings.bubble_corner}
              onChange={(bubble_corner) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, bubble_corner } }))
              }
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">尺寸</div>
            <Segmented
              value={settings.bubble_size}
              options={[
                { value: 'small', label: '小' },
                { value: 'medium', label: '中' },
                { value: 'large', label: '大' },
              ]}
              onChange={(bubble_size) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, bubble_size } }))
              }
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">不透明度</div>
            <div className="slider-wrap">
              <input
                type="range"
                min={35}
                max={100}
                step={1}
                value={opacityPercent}
                onChange={(e) =>
                  onChange((c) => ({
                    ...c,
                    settings: { ...c.settings, bubble_opacity: Number(e.target.value) / 100 },
                  }))
                }
              />
              <span className="slider-value">{opacityPercent}%</span>
            </div>
          </div>
          <div className="setting-row">
            <div className="setting-label">显示计时</div>
            <Switch
              checked={settings.bubble_show_timer}
              onChange={(bubble_show_timer) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, bubble_show_timer } }))
              }
              label="显示计时"
            />
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>录制时</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">隐藏主窗口</div>
            <Switch
              checked={settings.hide_main}
              onChange={(hide_main) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, hide_main } }))
              }
              label="录制时隐藏主窗口"
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">停止后恢复主窗口</div>
            <Switch
              checked={settings.restore_main}
              onChange={(restore_main) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, restore_main } }))
              }
              label="停止后恢复主窗口"
            />
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>关于</h2>
        <div className="card about-card">
          <img src="/favicon.svg" alt="" className="about-mark" />
          <div>
            <div className="about-name">Light Screen</div>
            <div className="about-version">版本 0.1.0</div>
          </div>
        </div>
      </section>
    </div>
  )
}
