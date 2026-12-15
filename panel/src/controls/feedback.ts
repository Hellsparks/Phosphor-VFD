import type { Feedback, Signal } from '../types'

/** How a control shows a game signal. `unknown` means no game data. */
export type Lit = 'on' | 'off' | 'busy' | 'warn' | 'unknown'

const OFF_WORDS = new Set(['', 'off', 'none', 'false', 'retracted', 'disabled', 'unspecified', 'unknown', 'closed', 'locked'])

const norm = (v: Signal) => String(v).toLowerCase()

/** Read a signal the way the module's feedback says. Matching is case-insensitive. */
export function lit(fb: Feedback, v: Signal | undefined): Lit {
  if (v === undefined) return 'unknown'
  const s = norm(v)
  const has = (list?: string[]) => !!list?.some((x) => x.toLowerCase() === s)
  if (has(fb.warn)) return 'warn'
  if (has(fb.busy)) return 'busy'
  if (fb.on?.length) return has(fb.on) ? 'on' : 'off'
  if (typeof v === 'boolean') return v ? 'on' : 'off'
  if (typeof v === 'number') return v !== 0 ? 'on' : 'off'
  return OFF_WORDS.has(s) ? 'off' : 'on'
}

/** Gauge fill 0..1 and the readout text. */
export function gauge(fb: Feedback, v: Signal | undefined): { fill: number; text: string } {
  if (typeof v === 'boolean') return { fill: v ? 1 : 0, text: v ? 'ON' : 'OFF' }
  if (typeof v !== 'number') return { fill: 0, text: v === undefined ? '---' : String(v).toUpperCase() }
  const max = fb.max && fb.max > 0 ? fb.max : 1
  const fill = Math.min(1, Math.max(0, v / max))
  if (fb.unit === '%') return { fill, text: `${Math.round((v / max) * 100)}%` }
  const abs = Math.abs(v)
  const num = abs >= 100 ? v.toFixed(0) : abs >= 10 ? v.toFixed(1) : v.toFixed(2)
  return { fill, text: fb.unit ? `${num} ${fb.unit.toUpperCase()}` : num }
}
