import { useEffect, useState, type KeyboardEvent } from 'react'
import { api } from '../../lib/api'

interface HotkeyInputProps {
  value: string
  onChange: (value: string) => void
  disabled?: boolean
}

const CODE_NAMES: Record<string, string> = {
  Space: 'Space',
  Enter: 'Enter',
  NumpadEnter: 'NumpadEnter',
  Tab: 'Tab',
  Backspace: 'Backspace',
  Delete: 'Delete',
  Insert: 'Insert',
  Home: 'Home',
  End: 'End',
  PageUp: 'PageUp',
  PageDown: 'PageDown',
  ArrowUp: 'ArrowUp',
  ArrowDown: 'ArrowDown',
  ArrowLeft: 'ArrowLeft',
  ArrowRight: 'ArrowRight',
  Minus: '-',
  Equal: '=',
  Comma: ',',
  Period: '.',
  Slash: '/',
  Semicolon: ';',
  Quote: "'",
  BracketLeft: '[',
  BracketRight: ']',
  Backslash: '\\',
  Backquote: '`',
  NumpadAdd: 'NumpadAdd',
  NumpadSubtract: 'NumpadSubtract',
  NumpadMultiply: 'NumpadMultiply',
  NumpadDivide: 'NumpadDivide',
  NumpadDecimal: 'NumpadDecimal',
}

function keyFromCode(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3)
  if (/^Digit[0-9]$/.test(code)) return code.slice(5)
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code
  if (/^Numpad[0-9]$/.test(code)) return `Numpad${code.slice(6)}`
  return CODE_NAMES[code] ?? null
}

export function HotkeyInput({ value, onChange, disabled }: HotkeyInputProps) {
  const [recording, setRecording] = useState(false)

  useEffect(() => {
    return () => {
      api.setHotkeyCapture(false).catch(() => {})
    }
  }, [])

  const begin = () => {
    if (disabled || recording) return
    setRecording(true)
    api.setHotkeyCapture(true).catch(() => {})
  }

  const end = () => {
    if (!recording) return
    setRecording(false)
    api.setHotkeyCapture(false).catch(() => {})
  }

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (!recording) {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault()
        begin()
      }
      return
    }
    event.preventDefault()
    event.stopPropagation()
    if (event.key === 'Escape') {
      end()
      event.currentTarget.blur()
      return
    }
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(event.key)) return
    const key = keyFromCode(event.code)
    if (!key) return
    const modifiers: string[] = []
    if (event.ctrlKey) modifiers.push('Ctrl')
    if (event.altKey) modifiers.push('Alt')
    if (event.shiftKey) modifiers.push('Shift')
    if (modifiers.length === 0) return
    onChange([...modifiers, key].join('+'))
    end()
    event.currentTarget.blur()
  }

  return (
    <div
      className={`hotkey-input ${recording ? 'recording' : ''} ${disabled ? 'disabled' : ''}`}
      role="button"
      tabIndex={disabled ? -1 : 0}
      onClick={begin}
      onFocus={() => {
        if (!recording) begin()
      }}
      onBlur={end}
      onKeyDown={onKeyDown}
      aria-label="录制热键"
    >
      {recording ? '按下组合键' : value}
    </div>
  )
}
