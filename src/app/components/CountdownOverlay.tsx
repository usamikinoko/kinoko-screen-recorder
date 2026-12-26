import { useEffect } from 'react'
import { Button } from 'antd'

interface CountdownOverlayProps {
  value: number
  onCancel: () => void
}

export function CountdownOverlay({ value, onCancel }: CountdownOverlayProps) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onCancel()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [onCancel])

  return (
    <div className="countdown-overlay" role="dialog" aria-modal="true">
      <div className="countdown-stage">
        <svg className="countdown-ring" viewBox="0 0 120 120">
          <circle cx="60" cy="60" r="54" className="ring-bg" />
          <circle key={value} cx="60" cy="60" r="54" className="ring-fg" />
        </svg>
        <div key={value} className="countdown-number">
          {value}
        </div>
      </div>
      <Button size="middle" className="countdown-cancel" onClick={onCancel}>
        取消
      </Button>
    </div>
  )
}
