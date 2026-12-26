import type { Quality } from './types'

export function pad(value: number): string {
  return String(Math.floor(value)).padStart(2, '0')
}

export function formatClock(ms: number, hours = true): string {
  const total = Math.max(0, Math.floor(ms / 1000))
  const h = Math.floor(total / 3600)
  const m = Math.floor((total % 3600) / 60)
  const s = total % 60
  if (hours || h > 0) return `${pad(h)}:${pad(m)}:${pad(s)}`
  return `${pad(m)}:${pad(s)}`
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  const units = ['KB', 'MB', 'GB']
  let value = bytes / 1024
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return `${value >= 100 ? value.toFixed(0) : value.toFixed(1)} ${units[unit]}`
}

export function formatDate(timestamp: number): string {
  const date = new Date(timestamp)
  const now = new Date()
  const time = `${pad(date.getHours())}:${pad(date.getMinutes())}`
  const dayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime()
  const diff = dayStart - new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime()
  if (diff === 0) return `今天 ${time}`
  if (diff === 86400000) return `昨天 ${time}`
  const base = `${date.getMonth() + 1}月${date.getDate()}日 ${time}`
  return date.getFullYear() === now.getFullYear() ? base : `${date.getFullYear()}年${base}`
}

export function formatMemory(bytes: number): string {
  const mb = bytes / (1024 * 1024)
  if (mb >= 1024) return `${(mb / 1024).toFixed(2)} GB`
  return `${mb.toFixed(mb >= 100 ? 0 : 1)} MB`
}

export function errorMessage(error: unknown): string {
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  return String(error)
}

export function fitOutputSize(sourceW: number, sourceH: number, quality: Quality): [number, number] {
  const cap = quality === '720p' ? [1280, 720] : quality === '1080p' ? [1920, 1080] : null
  let w = Math.max(2, sourceW)
  let h = Math.max(2, sourceH)
  if (cap) {
    const scale = Math.min(cap[0] / w, cap[1] / h, 1)
    w = Math.round(w * scale)
    h = Math.round(h * scale)
  }
  return [Math.max(2, w & ~1), Math.max(2, h & ~1)]
}


