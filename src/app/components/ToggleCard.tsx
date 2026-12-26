import type { ReactNode } from 'react'
import { Switch } from 'antd'

interface ToggleCardProps {
  icon: ReactNode
  label: string
  checked: boolean
  onChange: (value: boolean) => void
  disabled?: boolean
}

export function ToggleCard({ icon, label, checked, onChange, disabled }: ToggleCardProps) {
  return (
    <div className={`toggle-card ${checked ? 'active' : ''} ${disabled ? 'disabled' : ''}`}>
      <span className="toggle-card-icon">{icon}</span>
      <span className="toggle-card-label">{label}</span>
      <Switch
        size="small"
        checked={checked}
        onChange={onChange}
        disabled={disabled}
        aria-label={label}
      />
    </div>
  )
}
