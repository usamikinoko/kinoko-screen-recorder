interface CountdownOverlayProps {
  value: number
  onCancel: () => void
}

export function CountdownOverlay({ value, onCancel }: CountdownOverlayProps) {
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
      <button type="button" className="btn secondary countdown-cancel" onClick={onCancel}>
        取消
      </button>
    </div>
  )
}
