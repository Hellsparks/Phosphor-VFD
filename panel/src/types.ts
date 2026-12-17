// Mirrors crates/vfd-core. Keep in sync with module.rs and protocol.rs.

export type Axis = 'x' | 'y' | 'z' | 'rx' | 'ry' | 'rz' | 'slider' | 'dial'
export type HatDir = 'up' | 'right' | 'down' | 'left'

export type Output =
  | { out: 'joy_button'; device?: number; button: number }
  | { out: 'axis'; device?: number; axis: Axis; invert?: boolean }
  | { out: 'hat'; device?: number; hat?: number; dir: HatDir }
  | { out: 'keys'; keys: string[] }
  | { out: 'macro'; steps: { keys: string[]; hold_ms?: number; delay_ms?: number }[] }
  | { out: 'none' }

export type ControlKind = 'button' | 'toggle' | 'hold' | 'rocker' | 'slider' | 'dpad' | 'knob' | 'stepper' | 'triangle' | 'xypad' | 'deco' | 'custom' | 'lamp' | 'gauge' | 'label'

export interface Rect { x: number; y: number; w: number; h: number }
export interface Canvas { w: number; h: number }

export interface Control {
  id: string
  kind: ControlKind
  label: string
  rect: Rect
  output: Output
  dirs?: Partial<Record<HatDir, Output>>
  latch?: 'latch' | 'pulse'
  initial?: number
  accent?: string
  feedback?: Feedback
  /** Star Citizen actions for the control profile export; the panel ignores them. */
  sc?: ScBind[]
  /** Triangle only: taps from the centre to a corner (default 4). */
  steps?: number
  /** Outline for button/hold/toggle (hex, chevron_left, chevron_right, tab) or deco (frame, rule, hatch). */
  shape?: string
  /** Custom only: runtime component name, loaded from /components/<name>.js. */
  component?: string
  /** Custom only: free settings for the component. */
  props?: Record<string, unknown>
}

/** A Star Citizen action, e.g. {map: 'spaceship_movement', action: 'v_toggle_landing_system'}. */
export interface ScBind {
  map: string
  action: string
  dir?: HatDir
  mode?: string
}

/** Binds a control to a game signal, e.g. {signal: 'gear', on: ['deployed'], busy: ['deploying']}. */
export interface Feedback {
  signal: string
  on?: string[]
  busy?: string[]
  warn?: string[]
  max?: number
  unit?: string
}

/** A game value from telemetry. */
export type Signal = boolean | number | string

export interface Page {
  id: string
  name: string
  short: string
  canvas: Canvas
  controls: Control[]
  phone?: { canvas: Canvas; rects: Record<string, Rect> }
}

export interface Module {
  format: 2
  id: string
  name: string
  author: string
  version: string
  skin?: string
  pages: Page[]
}

export type Value = boolean | number

export type ClientMsg =
  | { t: 'hello'; key: string; device: string; token: string }
  | { t: 'press'; id: string; down: boolean }
  | { t: 'toggle'; id: string; on: boolean }
  | { t: 'axis'; id: string; v: number }
  | { t: 'dir'; id: string; dir: HatDir; down: boolean }
  | { t: 'ping'; n: number }
  | { t: 'test'; output: Output; delay_ms: number }
  | { t: 'list_modules' }
  | { t: 'get_module'; id: string }
  | { t: 'save_module'; module: Module; activate: boolean }

export interface ModuleInfo {
  id: string
  name: string
  author: string
  version: string
  pages: string[]
  controls: number
  builtin: boolean
}

export type ServerMsg =
  | {
      t: 'welcome'
      host: string
      output: string
      module: Module
      state: Record<string, Value>
      signals?: Record<string, Signal>
      game?: string
    }
  | { t: 'signals'; values: Record<string, Signal>; gone?: string[] }
  | { t: 'game'; state: string }
  | { t: 'module'; module: Module; state: Record<string, Value> }
  | { t: 'state'; id: string; value: Value }
  | { t: 'fired'; label: string }
  | { t: 'pong'; n: number }
  | { t: 'pending'; id: string }
  | { t: 'modules'; active: string; modules: ModuleInfo[] }
  | { t: 'module_data'; module: Module }
  | { t: 'saved'; id: string }
  | { t: 'error'; msg: string }

/** Short code shown on a control, e.g. JOY 04, AXIS Z, KEY ALT+D. */
export function outputLabel(o: Output | undefined, compact = false): string {
  if (!o) return ''
  const pad = (n: number) => String(n).padStart(2, '0')
  switch (o.out) {
    case 'joy_button':
      return compact ? `J${pad(o.button)}` : `JOY ${pad(o.button)}`
    case 'axis':
      return compact ? o.axis.toUpperCase() : `AXIS ${o.axis.toUpperCase()}`
    case 'hat':
      return `HAT${o.hat ?? 1}`
    case 'keys':
      return `KEY ${o.keys.map((k) => k.replace(/^l(alt|ctrl|shift)$/, '$1')).join('+').toUpperCase()}`
    case 'macro':
      return 'MACRO'
    default:
      return ''
  }
}
