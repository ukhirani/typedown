// Shared interface controls. Styles in controls.css.

import type { ReactNode } from 'react'
import { ChevronLeft } from 'lucide-react'
import './controls.css'

/** A screen's title row: an optional back button, the title, and actions on the right. */
export function PageHeader({ title, onBack, backLabel, children }: { title: ReactNode; onBack?: () => void; backLabel?: string; children?: ReactNode }) {
  return (
    <header className="page-header">
      {onBack && (
        <button type="button" className="btn btn-ghost btn-sm back" onClick={onBack}>
          <ChevronLeft className="icon" /> {backLabel}
        </button>
      )}
      <div className="page-title-row">
        <h1 className="page-title">{title}</h1>
        {children && <div className="page-actions">{children}</div>}
      </div>
    </header>
  )
}

/** A titled group of setting rows on one tonal surface. */
export function Group({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <section className="group">
      <h2 className="group-title">{title}</h2>
      <div className="group-body">{children}</div>
      {note && <p className="group-note">{note}</p>}
    </section>
  )
}

/** One setting: label and optional hint on the left, its control on the right. */
export function Row({ label, hint, icon, children, htmlFor }: { label: string; hint?: string; icon?: ReactNode; children?: ReactNode; htmlFor?: string }) {
  return (
    <div className="row">
      {icon && <span className="row-icon">{icon}</span>}
      <label className="row-text" htmlFor={htmlFor}>
        <span className="row-label">{label}</span>
        {hint && <span className="row-hint">{hint}</span>}
      </label>
      {children && <div className="row-control">{children}</div>}
    </div>
  )
}

export function Switch({ checked, onChange, label, id }: { checked: boolean; onChange: (v: boolean) => void; label: string; id?: string }) {
  return (
    <button id={id} type="button" role="switch" aria-checked={checked} aria-label={label} className="switch" onClick={() => onChange(!checked)}>
      <span className="switch-thumb" />
    </button>
  )
}

export function Segmented<T extends string>({ value, options, onChange, label }: { value: T; options: { value: T; label: ReactNode }[]; onChange: (v: T) => void; label: string }) {
  return (
    <div className="segmented" role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button key={o.value} type="button" role="radio" aria-checked={o.value === value} className="segment" onClick={() => onChange(o.value)}>
          {o.label}
        </button>
      ))}
    </div>
  )
}

/** A volume-style slider from 0 to 1; the filled track shows the value. */
export function Slider({ value, onChange, label, disabled }: { value: number; onChange: (v: number) => void; label: string; disabled?: boolean }) {
  return (
    <input
      type="range"
      className="slider"
      min={0}
      max={1}
      step={0.05}
      value={value}
      disabled={disabled}
      aria-label={label}
      style={{ '--fill': `${value * 100}%` } as React.CSSProperties}
      onChange={(e) => onChange(+e.target.value)}
    />
  )
}
