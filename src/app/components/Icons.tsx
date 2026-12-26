import type { SVGProps } from 'react'

type IconProps = SVGProps<SVGSVGElement> & { size?: number }

function Base({ size = 18, children, ...props }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      {...props}
    >
      {children}
    </svg>
  )
}

export const RecordIcon = (p: IconProps) => (
  <Base {...p}>
    <circle cx="12" cy="12" r="6.5" fill="currentColor" stroke="none" />
  </Base>
)

export const StopIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="6.5" y="6.5" width="11" height="11" rx="2.2" fill="currentColor" stroke="none" />
  </Base>
)

export const PauseIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="6.5" y="5.5" width="3.6" height="13" rx="1.2" fill="currentColor" stroke="none" />
    <rect x="13.9" y="5.5" width="3.6" height="13" rx="1.2" fill="currentColor" stroke="none" />
  </Base>
)

export const PlayIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M8 5.8v12.4a.8.8 0 0 0 1.2.7l10-6.2a.8.8 0 0 0 0-1.4l-10-6.2A.8.8 0 0 0 8 5.8Z" fill="currentColor" stroke="none" />
  </Base>
)

export const SettingsIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M4 7h9M17 7h3M4 17h3M11 17h9M4 12h4M12 12h8" />
    <circle cx="15" cy="7" r="2" />
    <circle cx="9" cy="17" r="2" />
    <circle cx="10" cy="12" r="2" />
  </Base>
)

export const FilmIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="3" y="4.5" width="18" height="15" rx="3" />
    <path d="M7.5 4.5v15M16.5 4.5v15M3 9.5h4.5M3 14.5h4.5M16.5 9.5H21M16.5 14.5H21" />
  </Base>
)

export const FolderIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M3.5 7.5A2.5 2.5 0 0 1 6 5h3.2a2 2 0 0 1 1.6.8l1.1 1.4H18a2.5 2.5 0 0 1 2.5 2.5v6.8A2.5 2.5 0 0 1 18 19H6a2.5 2.5 0 0 1-2.5-2.5v-9Z" />
  </Base>
)

export const FolderOpenIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M3.5 8A2.5 2.5 0 0 1 6 5.5h3l2 2h6.5A2.5 2.5 0 0 1 20 10v.5" />
    <path d="M4.2 11h16.2a1 1 0 0 1 1 1.2l-1.7 5.4a2 2 0 0 1-1.9 1.4H5.6a2 2 0 0 1-2-1.7L3 12.2A1 1 0 0 1 4.2 11Z" />
  </Base>
)

export const TrashIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M4.5 7h15M9.5 7V5.2A1.2 1.2 0 0 1 10.7 4h2.6a1.2 1.2 0 0 1 1.2 1.2V7M6.5 7l.8 11.2A2 2 0 0 0 9.3 20h5.4a2 2 0 0 0 2-1.8L17.5 7M10 11v5M14 11v5" />
  </Base>
)

export const VolumeIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M4 9.5h3.2L12 5.5v13l-4.8-4H4a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1Z" />
    <path d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a7.8 7.8 0 0 1 0 11" />
  </Base>
)

export const MicIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="9" y="3" width="6" height="11" rx="3" />
    <path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3M8.5 21h7" />
  </Base>
)

export const CursorIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M6 3.8 18.6 11l-5.4 1.6L10.6 18 6 3.8Z" />
    <path d="M13.8 13.2 18.5 19" />
  </Base>
)

export const MinimizeIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M5 12h14" />
  </Base>
)

export const MaximizeIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="5.5" y="5.5" width="13" height="13" rx="1.8" />
  </Base>
)

export const CloseIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M6 6l12 12M18 6 6 18" />
  </Base>
)

export const CheckIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="m5 12.5 4.5 4.5L19 7.5" />
  </Base>
)

export const ChevronRightIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="m9 5.5 6.5 6.5L9 18.5" />
  </Base>
)

export const MonitorIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="3" y="4.5" width="18" height="12" rx="2.2" />
    <path d="M8.5 20h7M12 16.5V20" />
  </Base>
)

export const SlidersIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M4 8h10M18 8h2M4 16h2M10 16h10" />
    <circle cx="16" cy="8" r="2" />
    <circle cx="8" cy="16" r="2" />
  </Base>
)

export const RestoreIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="4.5" y="8.5" width="10" height="10" rx="1.8" />
    <path d="M8.5 8.5V7A2 2 0 0 1 10.5 5h7A2 2 0 0 1 19.5 7v7a2 2 0 0 1-2 2h-1.5" />
  </Base>
)

export const WindowIcon = (p: IconProps) => (
  <Base {...p}>
    <rect x="3.5" y="5" width="17" height="14" rx="2.2" />
    <path d="M3.5 9h17" />
    <path d="M6.5 7h.01M9 7h.01" />
  </Base>
)

export const CropIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M6.5 4v12.5a1 1 0 0 0 1 1H20" />
    <path d="M4 6.5h12.5a1 1 0 0 1 1 1V20" />
  </Base>
)

export const RefreshIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M19 8.5A7.5 7.5 0 1 0 19.5 14" />
    <path d="M19.5 4v4.5H15" />
  </Base>
)

export const ResetIcon = (p: IconProps) => (
  <Base {...p}>
    <path d="M4.5 8.5h4V4.5" />
    <path d="M4.8 8.5A8 8 0 1 1 4 13" />
  </Base>
)

export const GitHubIcon = ({ size = 16, ...props }: IconProps) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
    {...props}
  >
    <path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56v-2.17c-3.2.7-3.87-1.36-3.87-1.36-.52-1.33-1.28-1.69-1.28-1.69-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.71 1.26 3.37.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.68 0-1.26.45-2.28 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.17 1.18a11 11 0 0 1 5.77 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.83 1.19 3.09 0 4.41-2.69 5.38-5.26 5.67.41.36.78 1.07.78 2.16v3.2c0 .31.21.68.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z" />
  </svg>
)

