import type { BubbleCorner } from '../../lib/types'

const corners: { value: BubbleCorner; label: string }[] = [
  { value: 'top-left', label: '左上' },
  { value: 'top-right', label: '右上' },
  { value: 'bottom-left', label: '左下' },
  { value: 'bottom-right', label: '右下' },
]

interface CornerPickerProps {
  value: BubbleCorner
  onChange: (value: BubbleCorner) => void
}

export function CornerPicker({ value, onChange }: CornerPickerProps) {
  return (
    <div className="corner-picker" role="group">
      {corners.map((corner) => (
        <button
          key={corner.value}
          type="button"
          className={`corner-option ${corner.value === value ? 'active' : ''}`}
          onClick={() => onChange(corner.value)}
        >
          <span className={`corner-mini ${corner.value}`}>
            <span className="corner-dot" />
          </span>
          <span>{corner.label}</span>
        </button>
      ))}
    </div>
  )
}
