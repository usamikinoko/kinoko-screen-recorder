import { Button, Segmented, Slider, Switch } from 'antd'
import type { AppConfig, BubbleSize } from '../../lib/types'
import { FolderIcon, FolderOpenIcon, ResetIcon } from './Icons'

interface SettingsPageProps {
  config: AppConfig
  onChange: (updater: (config: AppConfig) => AppConfig) => void
  onOpenSaveDir: () => void
  onChooseDir: () => void
  onResetBubblePosition: () => void
}

export function SettingsPage({
  config,
  onChange,
  onOpenSaveDir,
  onChooseDir,
  onResetBubblePosition,
}: SettingsPageProps) {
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
            <Button size="small" onClick={onChooseDir} icon={<FolderIcon size={14} />}>
              更改
            </Button>
            <Button size="small" onClick={onOpenSaveDir} icon={<FolderOpenIcon size={14} />}>
              打开
            </Button>
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>悬浮球</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">尺寸</div>
            <Segmented
              size="small"
              value={settings.bubble_size}
              options={[
                { value: 'small', label: '小' },
                { value: 'medium', label: '中' },
                { value: 'large', label: '大' },
              ]}
              onChange={(bubble_size) =>
                onChange((c) => ({
                  ...c,
                  settings: { ...c.settings, bubble_size: bubble_size as BubbleSize },
                }))
              }
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">不透明度</div>
            <div className="slider-wrap">
              <div className="slider-box">
                <Slider
                  min={35}
                  max={100}
                  step={1}
                  value={opacityPercent}
                  onChange={(value) =>
                    onChange((c) => ({
                      ...c,
                      settings: { ...c.settings, bubble_opacity: value / 100 },
                    }))
                  }
                  tooltip={{ formatter: (value) => `${value}%` }}
                />
              </div>
              <span className="slider-value">{opacityPercent}%</span>
            </div>
          </div>
          <div className="setting-row">
            <div className="setting-label">显示计时</div>
            <Switch
              size="small"
              checked={settings.bubble_show_timer}
              onChange={(bubble_show_timer) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, bubble_show_timer } }))
              }
              aria-label="显示计时"
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">悬浮球位置</div>
            <Button size="small" onClick={onResetBubblePosition} icon={<ResetIcon size={14} />}>
              重置位置
            </Button>
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>录制时</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">隐藏主窗口</div>
            <Switch
              size="small"
              checked={settings.hide_main}
              onChange={(hide_main) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, hide_main } }))
              }
              aria-label="录制时隐藏主窗口"
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">停止后恢复主窗口</div>
            <Switch
              size="small"
              checked={settings.restore_main}
              onChange={(restore_main) =>
                onChange((c) => ({ ...c, settings: { ...c.settings, restore_main } }))
              }
              aria-label="停止后恢复主窗口"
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
