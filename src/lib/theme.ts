import { theme as antdTheme, type ThemeConfig } from 'antd'
import type { PrimaryColor, Settings } from './types'

export interface PrimaryMeta {
  value: PrimaryColor
  label: string
  color: string
  contrast: string
}

export type Appearance = Pick<Settings, 'theme' | 'primary_color'>

export const PRIMARY_COLORS: PrimaryMeta[] = [
  { value: 'red', label: '红色', color: '#e5484d', contrast: '#ffffff' },
  { value: 'orange', label: '橙色', color: '#f07a32', contrast: '#ffffff' },
  { value: 'yellow', label: '黄色', color: '#e2a91c', contrast: '#1b1400' },
  { value: 'green', label: '绿色', color: '#3d9a68', contrast: '#ffffff' },
  { value: 'blue', label: '蓝色', color: '#3b82f6', contrast: '#ffffff' },
  { value: 'cyan', label: '青色', color: '#12a7b8', contrast: '#ffffff' },
  { value: 'purple', label: '紫色', color: '#8b5cf6', contrast: '#ffffff' },
  { value: 'gray', label: '灰色', color: '#6b7280', contrast: '#ffffff' },
]

export function primaryMeta(value: PrimaryColor): PrimaryMeta {
  return PRIMARY_COLORS.find((item) => item.value === value) ?? PRIMARY_COLORS[0]
}

function hexToRgb(hex: string): [number, number, number] {
  const value = hex.replace('#', '')
  return [
    parseInt(value.slice(0, 2), 16),
    parseInt(value.slice(2, 4), 16),
    parseInt(value.slice(4, 6), 16),
  ]
}

function toHex(rgb: [number, number, number]): string {
  return `#${rgb.map((part) => Math.max(0, Math.min(255, Math.round(part))).toString(16).padStart(2, '0')).join('')}`
}

function mix(base: string, target: string, amount: number): string {
  const a = hexToRgb(base)
  const b = hexToRgb(target)
  return toHex([
    a[0] + (b[0] - a[0]) * amount,
    a[1] + (b[1] - a[1]) * amount,
    a[2] + (b[2] - a[2]) * amount,
  ])
}

function rgba(base: string, alpha: number): string {
  const [r, g, b] = hexToRgb(base)
  return `rgba(${r}, ${g}, ${b}, ${alpha})`
}

export function accentStrong(base: string, theme: Appearance['theme']): string {
  return theme === 'dark' ? mix(base, '#ffffff', 0.16) : mix(base, '#000000', 0.12)
}

export function applyAppearance(settings: Appearance) {
  const root = document.documentElement
  const meta = primaryMeta(settings.primary_color)
  const base = meta.color
  root.dataset.theme = settings.theme
  root.style.colorScheme = settings.theme
  root.style.setProperty('--accent', base)
  root.style.setProperty('--accent-strong', accentStrong(base, settings.theme))
  root.style.setProperty(
    '--accent-soft',
    settings.theme === 'dark' ? rgba(base, 0.2) : rgba(base, 0.1),
  )
  root.style.setProperty('--accent-border', rgba(base, 0.38))
  root.style.setProperty('--accent-contrast', meta.contrast)
}

export function buildAntdTheme(settings: Appearance): ThemeConfig {
  const meta = primaryMeta(settings.primary_color)
  const base = meta.color
  const strong = accentStrong(base, settings.theme)
  const dark = settings.theme === 'dark'
  const fontFamily =
    '"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", system-ui, sans-serif'
  return {
    algorithm: dark ? antdTheme.darkAlgorithm : antdTheme.defaultAlgorithm,
    token: {
      colorPrimary: base,
      colorPrimaryHover: strong,
      colorPrimaryActive: strong,
      colorInfo: base,
      colorSuccess: base,
      colorWarning: base,
      colorError: base,
      colorLink: base,
      colorTextLightSolid: meta.contrast,
      colorText: dark ? '#f1f1ef' : '#171717',
      colorTextSecondary: dark ? '#a2a09a' : '#7b7871',
      colorTextTertiary: dark ? '#777570' : '#a39f96',
      colorBorder: dark ? '#303236' : '#e8e5de',
      colorBorderSecondary: dark ? '#25272b' : '#efede7',
      colorBgContainer: dark ? '#18191c' : '#ffffff',
      colorBgElevated: dark ? '#212327' : '#ffffff',
      colorBgLayout: dark ? '#111214' : '#f4f3ef',
      colorFillSecondary: dark ? 'rgba(255,255,255,0.07)' : 'rgba(0,0,0,0.045)',
      colorFillTertiary: dark ? 'rgba(255,255,255,0.045)' : 'rgba(0,0,0,0.03)',
      colorFillQuaternary: dark ? 'rgba(255,255,255,0.03)' : 'rgba(0,0,0,0.02)',
      borderRadius: 4,
      borderRadiusSM: 4,
      borderRadiusXS: 4,
      borderRadiusLG: 4,
      controlHeight: 30,
      controlHeightSM: 26,
      fontSize: 14,
      fontFamily,
      lineWidth: 1,
      motionDurationMid: '0.16s',
      boxShadowSecondary: dark
        ? '0 10px 30px rgba(0, 0, 0, 0.42)'
        : '0 8px 26px rgba(20, 20, 20, 0.12)',
    },
    components: {
      Segmented: {
        trackBg: dark ? '#24262a' : '#f1efe9',
        itemSelectedBg: dark ? '#34373d' : '#ffffff',
        itemColor: dark ? '#a2a09a' : '#7b7871',
        itemHoverColor: dark ? '#f1f1ef' : '#171717',
        itemSelectedColor: dark ? '#f1f1ef' : '#171717',
        itemHoverBg: dark ? 'rgba(255,255,255,0.06)' : 'rgba(0,0,0,0.04)',
        trackPadding: 2,
      },
      Button: {
        fontWeight: 550,
        primaryShadow: 'none',
        defaultShadow: 'none',
        dangerShadow: 'none',
      },
    },
  }
}
