import { useMemo, useState } from 'react'
import { Button, Segmented, Slider, Switch, Tooltip } from 'antd'
import type {
  BitratePreset,
  PrimaryDisplay,
  Quality,
  RecorderStatus,
  Recording,
  RecordingOptions,
  RecordMode,
} from '../../lib/types'
import { fitOutputSize } from '../../lib/format'
import {
  ChevronRightIcon,
  CropIcon,
  CursorIcon,
  MicIcon,
  MonitorIcon,
  RecordIcon,
  VolumeIcon,
  WindowIcon,
} from './Icons'
import { HistoryList } from './HistoryList'
import { RecordingBar } from './RecordingBar'
import { ToggleCard } from './ToggleCard'
import { WindowPicker } from './WindowPicker'

interface RecordPageProps {
  options: RecordingOptions
  status: RecorderStatus
  recordings: Recording[]
  display: PrimaryDisplay | null
  starting: boolean
  busy: boolean
  onOptionsChange: (options: RecordingOptions) => void
  onBeginRegionSelection: () => void
  onStart: () => void
  onTogglePause: () => void
  onStop: () => void
  onOpenRecording: (id: string) => void
  onRevealRecording: (id: string) => void
  onDeleteRecording: (id: string) => void
}

const qualityOptions: { value: Quality; label: string }[] = [
  { value: 'native', label: '原始' },
  { value: '1080p', label: '1080p' },
  { value: '720p', label: '720p' },
]

const bitrateOptions: { value: BitratePreset; label: string }[] = [
  { value: 'standard', label: '标准' },
  { value: 'high', label: '高' },
  { value: 'ultra', label: '极高' },
]

const modeOptions: { value: RecordMode; label: React.ReactNode }[] = [
  {
    value: 'fullscreen',
    label: (
      <span className="segmented-with-icon">
        <MonitorIcon size={14} />
        全屏
      </span>
    ),
  },
  {
    value: 'window',
    label: (
      <span className="segmented-with-icon">
        <WindowIcon size={14} />
        窗口
      </span>
    ),
  },
  {
    value: 'region',
    label: (
      <span className="segmented-with-icon">
        <CropIcon size={14} />
        选区
      </span>
    ),
  },
]

export function RecordPage({
  options,
  status,
  recordings,
  display,
  starting,
  busy,
  onOptionsChange,
  onBeginRegionSelection,
  onStart,
  onTogglePause,
  onStop,
  onOpenRecording,
  onRevealRecording,
  onDeleteRecording,
}: RecordPageProps) {
  const [pickerOpen, setPickerOpen] = useState(false)
  const locked = status.active || starting
  const statusLabel = status.active ? (status.paused ? '已暂停' : '录制中') : '就绪'
  const statusClass = status.active ? (status.paused ? 'paused' : 'live') : ''

  const sourceSize = useMemo<[number, number]>(() => {
    if (options.mode === 'region' && options.region) {
      return [options.region.width, options.region.height]
    }
    if (
      options.mode === 'window' &&
      options.window_width &&
      options.window_height
    ) {
      return [options.window_width, options.window_height]
    }
    if (display) return [display.width, display.height]
    return [1920, 1080]
  }, [options.mode, options.region, options.window_width, options.window_height, display])

  const [outW, outH] = useMemo(
    () => fitOutputSize(sourceSize[0], sourceSize[1], options.quality),
    [sourceSize, options.quality],
  )
  const saturationPercent = Math.round(options.saturation * 100)

  const selectMode = (mode: RecordMode) => {
    onOptionsChange({ ...options, mode })
    if (mode === 'window' && !options.window_id) setPickerOpen(true)
    if (mode === 'region' && !options.region) onBeginRegionSelection()
  }

  const handleStart = () => {
    if (options.mode === 'window' && !options.window_id) {
      setPickerOpen(true)
      return
    }
    if (options.mode === 'region' && !options.region) {
      onBeginRegionSelection()
      return
    }
    onStart()
  }

  const targetContent =
    options.mode === 'window' ? (
      <button
        type="button"
        className="target-card"
        disabled={locked}
        onClick={() => setPickerOpen(true)}
      >
        <span className="target-icon">
          <WindowIcon size={18} />
        </span>
        <span className="target-main">
          <span className="target-title">{options.window_title || '选择窗口'}</span>
          <span className="target-meta">
            {options.window_width && options.window_height
              ? `${options.window_width}×${options.window_height} · 捕获窗口`
              : '未选择窗口'}
          </span>
        </span>
        <ChevronRightIcon size={15} />
      </button>
    ) : options.mode === 'region' ? (
      <button
        type="button"
        className="target-card"
        disabled={locked}
        onClick={onBeginRegionSelection}
      >
        <span className="target-icon">
          <CropIcon size={18} />
        </span>
        <span className="target-main">
          <span className="target-title">
            {options.region ? '已选择录制区域' : '选择录制区域'}
          </span>
          <span className="target-meta">
            {options.region
              ? `${options.region.width}×${options.region.height} · (${options.region.x}, ${options.region.y})`
              : '在屏幕上框选范围'}
          </span>
        </span>
        <ChevronRightIcon size={15} />
      </button>
    ) : null

  return (
    <div className="page">
      <div className="page-head">
        <h1>录制</h1>
        <span className={`status-pill ${statusClass}`}>
          <span className="status-dot" />
          {statusLabel}
        </span>
      </div>

      <section className="card options-card">
        <div className="option-row">
          <div className="option-label">
            画质
            <span className="value-note">
              {outW}×{outH}
            </span>
          </div>
          <Segmented
            size="small"
            value={options.quality}
            options={qualityOptions}
            onChange={(value) => onOptionsChange({ ...options, quality: value as Quality })}
            disabled={locked}
          />
        </div>

        <div className="option-row">
          <div className="option-label">帧率</div>
          <Segmented
            size="small"
            value={options.fps}
            options={[
              { value: 30, label: '30 fps' },
              { value: 60, label: '60 fps' },
            ]}
            onChange={(value) => onOptionsChange({ ...options, fps: Number(value) })}
            disabled={locked}
          />
        </div>

        <div className="option-row">
          <div className="option-label">录制模式</div>
          <Segmented
            size="small"
            value={options.mode}
            options={modeOptions}
            onChange={(value) => selectMode(value as RecordMode)}
            disabled={locked}
          />
        </div>

        {targetContent && <div className="target-row">{targetContent}</div>}

        <div className="option-row">
          <div className="option-label">
            码率
            <Tooltip title="根据画面复杂度自动调整码率，静态画面更省空间">
              <span className="value-note">智能可变</span>
            </Tooltip>
          </div>
          <Segmented
            size="small"
            value={options.bitrate}
            options={bitrateOptions}
            onChange={(value) => onOptionsChange({ ...options, bitrate: value as BitratePreset })}
            disabled={locked}
          />
        </div>

        <div className="option-row">
          <div className="option-label">饱和度</div>
          <div className="slider-wrap">
            <Tooltip title="双击恢复 100%">
              <div className="slider-box" onDoubleClick={() => onOptionsChange({ ...options, saturation: 1 })}>
                <Slider
                  min={70}
                  max={150}
                  step={1}
                  value={saturationPercent}
                  onChange={(value) => onOptionsChange({ ...options, saturation: value / 100 })}
                  disabled={locked}
                  tooltip={{ formatter: (value) => `${value}%` }}
                />
              </div>
            </Tooltip>
            <span className="slider-value">{saturationPercent}%</span>
          </div>
        </div>

        <div className="option-block">
          <div className="option-label">音频</div>
          <div className="toggle-grid">
            <ToggleCard
              icon={<VolumeIcon size={17} />}
              label="系统声音"
              checked={options.system_audio}
              onChange={(system_audio) => onOptionsChange({ ...options, system_audio })}
              disabled={locked}
            />
            <ToggleCard
              icon={<MicIcon size={17} />}
              label="麦克风"
              checked={options.microphone}
              onChange={(microphone) => onOptionsChange({ ...options, microphone })}
              disabled={locked}
            />
          </div>
        </div>

        <div className="option-row">
          <div className="option-label with-icon">
            <CursorIcon size={16} />
            鼠标指针
          </div>
          <Switch
            size="small"
            checked={options.show_cursor}
            onChange={(show_cursor) => onOptionsChange({ ...options, show_cursor })}
            disabled={locked}
            aria-label="显示鼠标指针"
          />
        </div>
      </section>

      {status.active ? (
        <RecordingBar status={status} busy={busy} onTogglePause={onTogglePause} onStop={onStop} />
      ) : (
        <Button
          type="primary"
          className="record-button"
          onClick={handleStart}
          loading={starting}
          icon={<RecordIcon size={18} />}
          block
        >
          开始录制
        </Button>
      )}

      <section className="history-section">
        <div className="section-head">
          <h2>最近录制</h2>
          <span className="count-badge">{recordings.length}</span>
        </div>
        <HistoryList
          recordings={recordings}
          onOpen={onOpenRecording}
          onReveal={onRevealRecording}
          onDelete={onDeleteRecording}
        />
      </section>

      <WindowPicker
        open={pickerOpen}
        selectedId={options.window_id}
        onClose={() => setPickerOpen(false)}
        onSelect={(item) => {
          onOptionsChange({
            ...options,
            mode: 'window',
            window_id: item.id,
            window_title: item.title,
            window_width: item.width,
            window_height: item.height,
          })
          setPickerOpen(false)
        }}
      />
    </div>
  )
}
