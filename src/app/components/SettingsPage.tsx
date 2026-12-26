import { useEffect, useState } from 'react'
import { Button, Segmented, Select, Slider, Switch } from 'antd'
import { api } from '../../lib/api'
import type { AppConfig, BubbleSize, HotkeyStatus, PrimaryColor } from '../../lib/types'
import { PRIMARY_COLORS } from '../../lib/theme'
import { HotkeyInput } from './HotkeyInput'
import { FolderIcon, FolderOpenIcon, ResetIcon } from './Icons'

interface SettingsPageProps {
  config: AppConfig
  onChange: (updater: (config: AppConfig) => AppConfig) => void
  onOpenSaveDir: () => void
  onChooseDir: () => void
  onResetBubblePosition: () => void
}

const pollOptions = [
  { value: 500, label: '0.5 秒' },
  { value: 1000, label: '1 秒' },
  { value: 2000, label: '2 秒' },
  { value: 3000, label: '3 秒' },
  { value: 5000, label: '5 秒' },
  { value: 10000, label: '10 秒' },
]

export function SettingsPage({
  config,
  onChange,
  onOpenSaveDir,
  onChooseDir,
  onResetBubblePosition,
}: SettingsPageProps) {
  const { settings } = config
  const opacityPercent = Math.round(settings.bubble_opacity * 100)
  const [hotkeyStatus, setHotkeyStatus] = useState<HotkeyStatus | null>(null)

  useEffect(() => {
    let alive = true
    api
      .getHotkeyStatus()
      .then((status) => {
        if (alive) setHotkeyStatus(status)
      })
      .catch(() => {})
    return () => {
      alive = false
    }
  }, [config])

  const colorOptions = PRIMARY_COLORS.map((item) => ({
    value: item.value,
    label: (
      <span className="color-option">
        <span className="color-swatch" style={{ background: item.color }} />
        {item.label}
      </span>
    ),
  }))

  return (
    <div className="page">
      <div className="page-head">
        <h1>设置</h1>
      </div>

      <section className="settings-section">
        <h2>外观</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">深色主题</div>
            <Switch
              size="small"
              checked={settings.theme === 'dark'}
              onChange={(checked) =>
                onChange((c) => ({
                  ...c,
                  settings: { ...c.settings, theme: checked ? 'dark' : 'light' },
                }))
              }
              aria-label="深色主题"
            />
          </div>
          <div className="setting-row">
            <div className="setting-label">主题色</div>
            <Select
              size="small"
              className="color-select"
              value={settings.primary_color}
              options={colorOptions}
              onChange={(primary_color) =>
                onChange((c) => ({
                  ...c,
                  settings: { ...c.settings, primary_color: primary_color as PrimaryColor },
                }))
              }
              popupMatchSelectWidth={false}
            />
          </div>
        </div>
      </section>

      <section className="settings-section">
        <h2>录制</h2>
        <div className="card settings-card">
          <div className="setting-row">
            <div className="setting-label">录制热键</div>
            <div className="hotkey-controls">
              <HotkeyInput
                value={settings.hotkey}
                onChange={(hotkey) =>
                  onChange((c) => ({ ...c, settings: { ...c.settings, hotkey } }))
                }
              />
              <Button
                size="small"
                icon={<ResetIcon size={13} />}
                onClick={() =>
                  onChange((c) => ({
                    ...c,
                    settings: { ...c.settings, hotkey: 'Ctrl+Shift+R' },
                  }))
                }
              >
                重置
              </Button>
            </div>
          </div>
          {hotkeyStatus?.error && <div className="setting-error">{hotkeyStatus.error}</div>}
          <div className="setting-row">
            <div className="setting-label">内存刷新间隔</div>
            <Select
              size="small"
              className="poll-select"
              value={settings.memory_poll_ms}
              options={pollOptions}
              onChange={(memory_poll_ms) =>
                onChange((c) => ({
                  ...c,
                  settings: { ...c.settings, memory_poll_ms: Number(memory_poll_ms) },
                }))
              }
              popupMatchSelectWidth={false}
            />
          </div>
        </div>
      </section>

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
            <div className="about-name">Kinoko Screen Recorder</div>
            <div className="about-version">版本 0.1.0</div>
          </div>
        </div>
      </section>
    </div>
  )
}
