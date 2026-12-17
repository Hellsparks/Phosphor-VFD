import type { Axis, Control, ControlKind, HatDir, Module, Output, Page, Rect } from '../types'

export const GRID = 10
export const AXES: Axis[] = ['x', 'y', 'z', 'rx', 'ry', 'rz', 'slider', 'dial']
export const DIRS: HatDir[] = ['up', 'right', 'down', 'left']
export const KINDS: ControlKind[] = ['button', 'hold', 'toggle', 'rocker', 'slider', 'knob', 'stepper', 'dpad', 'triangle', 'xypad', 'lamp', 'gauge', 'label', 'deco']
export const BUILTIN_ID = 'phosphor.flight-deck'

export const snap = (v: number) => Math.round(v / GRID) * GRID
export const clone = <T>(v: T): T => structuredClone(v)

export const isAxisKind = (k: ControlKind) => k === 'slider' || k === 'knob'
export const usesDirs = (k: ControlKind) => k === 'dpad' || k === 'stepper' || k === 'triangle' || k === 'xypad'
/** Kinds that only show game state and fire nothing. */
export const isGameOnly = (k: ControlKind) => k === 'lamp' || k === 'gauge'
/** Kinds that can show a game signal. */
export const takesFeedback = (k: ControlKind) => isGameOnly(k) || k === 'toggle' || k === 'rocker'

/** Signal names the host makes from the game (vfd-telemetry aliases), for the picker. */
export const KNOWN_SIGNALS = [
  'gear', 'vtol', 'landed', 'lights', 'mode', 'mode.spooled', 'hull', 'shield', 'speed', 'fuel', 'qfuel',
  'heading', 'vspeed', 'g', 'altitude', 'radar', 'boost', 'boost.output', 'boost.reserve', 'boost.critical',
  ...['powerplants', 'engines', 'weapons', 'coolers', 'life_support', 'shield_generators'].map((f) => `power.${f}`),
  ...['coupled', 'esp', 'gsafe', 'cruise', 'limiter', 'proximity', 'gravity', 'stability'].map((f) => `ifcs.${f}`),
  ...['pwr', 'wpn', 'thr', 'shld', 'cool', 'qdrv', 'radr', 'prox', 'hit', 'misl'].map((f) => `ann.${f}`),
  'decoy', 'noise', 'health', 'oxygen', 'seat', 'in_ship', 'seated', 'ship',
]

export function defaultFeedback(kind: ControlKind): Control['feedback'] {
  if (kind === 'gauge') return { signal: 'fuel', max: 1, unit: '%' }
  if (kind === 'lamp') return { signal: 'gear', on: ['deployed'], busy: ['deploying', 'retracting'] }
  return undefined
}

/** Every joystick button any control uses, including d-pad and stepper directions. */
function usedButtons(m: Module): Set<number> {
  const used = new Set<number>()
  const add = (o?: Output) => o?.out === 'joy_button' && (o.device ?? 1) === 1 && used.add(o.button)
  for (const p of m.pages)
    for (const c of p.controls) {
      add(c.output)
      Object.values(c.dirs ?? {}).forEach(add)
    }
  return used
}

/** Lowest joystick button not used anywhere in the module. */
export function nextFreeButton(m: Module, skip: number[] = []): number {
  const used = usedButtons(m)
  skip.forEach((b) => used.add(b))
  for (let b = 1; b <= 128; b++) if (!used.has(b)) return b
  return 128
}

function usedAxes(m: Module): Set<Axis> {
  const s = new Set<Axis>()
  for (const p of m.pages) for (const c of p.controls) if (c.output.out === 'axis') s.add(c.output.axis)
  return s
}

export function uniqueId(m: Module, base: string): string {
  const ids = new Set(m.pages.flatMap((p) => p.controls.map((c) => c.id)))
  const stem = base.toLowerCase().replace(/[^a-z0-9_-]+/g, '-').replace(/^-|-$/g, '') || 'ctl'
  if (!ids.has(stem)) return stem
  for (let i = 2; ; i++) if (!ids.has(`${stem}-${i}`)) return `${stem}-${i}`
}

const SIZES: Record<ControlKind, [number, number]> = {
  button: [150, 70], hold: [150, 70], toggle: [150, 70], rocker: [220, 56],
  slider: [80, 280], knob: [130, 160], stepper: [220, 64], dpad: [200, 200], triangle: [300, 280], xypad: [240, 260], deco: [300, 300], custom: [200, 200], lamp: [150, 50], gauge: [240, 70], label: [300, 30],
}

/** Default output for a kind, picking free buttons and axes. */
export function defaultOutput(m: Module, kind: ControlKind): Pick<Control, 'output' | 'dirs'> {
  if (isAxisKind(kind)) {
    const used = usedAxes(m)
    return { output: { out: 'axis', device: 1, axis: AXES.find((a) => !used.has(a)) ?? 'slider' } }
  }
  if (kind === 'label' || kind === 'deco' || isGameOnly(kind)) return { output: { out: 'none' } }
  if (kind === 'xypad') {
    const taken: number[] = []
    const joy = (): Output => {
      const button = nextFreeButton(m, taken)
      taken.push(button)
      return { out: 'joy_button', device: 1, button }
    }
    return { output: joy(), dirs: { up: joy(), down: joy(), left: joy(), right: joy() } }
  }
  if (kind === 'stepper') {
    const a = nextFreeButton(m)
    const b = nextFreeButton(m, [a])
    return { output: { out: 'none' }, dirs: { down: { out: 'joy_button', device: 1, button: a }, up: { out: 'joy_button', device: 1, button: b } } }
  }
  if (kind === 'triangle') {
    const taken: number[] = []
    const joy = (): Output => {
      const button = nextFreeButton(m, taken)
      taken.push(button)
      return { out: 'joy_button', device: 1, button }
    }
    return { output: { out: 'none' }, dirs: { left: joy(), right: joy(), down: joy(), up: joy() } }
  }
  if (kind === 'dpad') {
    return { output: { out: 'none' }, dirs: Object.fromEntries(DIRS.map((dir) => [dir, { out: 'hat', device: 1, hat: 1, dir }])) }
  }
  return { output: { out: 'joy_button', device: 1, button: nextFreeButton(m) } }
}

const overlaps = (a: Rect, b: Rect) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h

/** First grid spot where a w×h control fits without covering another one. */
export function freeSpot(page: Page, w: number, h: number): { x: number; y: number } | undefined {
  const pad = GRID
  for (let y = pad; y + h <= page.canvas.h; y += GRID * 2)
    for (let x = pad; x + w <= page.canvas.w; x += GRID * 2) {
      const r = { x: x - pad, y: y - pad, w: w + pad * 2, h: h + pad * 2 }
      if (!page.controls.some((c) => overlaps(r, c.rect))) return { x, y }
    }
  return undefined
}

export function newControl(m: Module, page: Page, kind: ControlKind, at?: { x: number; y: number }): Control {
  const [w, h] = SIZES[kind]
  const spot = freeSpot(page, w, h) ?? at ?? { x: 20, y: 20 }
  const x = Math.min(snap(spot.x), page.canvas.w - w)
  const y = Math.min(snap(spot.y), page.canvas.h - h)
  const label = kind === 'label' ? 'SECTION' : kind.toUpperCase()
  return {
    id: uniqueId(m, kind),
    kind,
    label,
    rect: { x: Math.max(0, x), y: Math.max(0, y), w, h },
    latch: kind === 'toggle' || kind === 'rocker' ? 'latch' : undefined,
    initial: 0,
    feedback: defaultFeedback(kind),
    ...defaultOutput(m, kind),
  }
}

export function clampRect(r: Rect, c: { w: number; h: number }): Rect {
  const w = Math.max(GRID * 2, Math.min(r.w, c.w))
  const h = Math.max(GRID * 2, Math.min(r.h, c.h))
  return { x: Math.max(0, Math.min(r.x, c.w - w)), y: Math.max(0, Math.min(r.y, c.h - h)), w, h }
}

/** Parse "lalt+d" into key names. */
export const parseKeys = (s: string) => s.split('+').map((k) => k.trim().toLowerCase()).filter(Boolean)

/** Quick checks before sending; the host does the full validation. */
export function problems(m: Module): string[] {
  const out: string[] = []
  const ids = new Set<string>()
  if (!m.id.trim()) out.push('Module needs an id.')
  if (!m.name.trim()) out.push('Module needs a name.')
  for (const p of m.pages) {
    if (!p.short || p.short.length > 4) out.push(`Page ${p.name}: short label must be 1-4 characters.`)
    for (const c of p.controls) {
      if (ids.has(c.id)) out.push(`Duplicate id ${c.id}.`)
      ids.add(c.id)
      if (c.output.out === 'keys' && !c.output.keys.length) out.push(`${c.id}: enter at least one key.`)
      if (isGameOnly(c.kind) && !c.feedback?.signal.trim()) out.push(`${c.id}: pick a game signal.`)
    }
  }
  return out
}
