import type { ClientMsg, Control, Signal, Value } from '../types'

/**
 * Control contract. A control is a factory that builds its own DOM and talks
 * to the host only through `ctx.send`. Styling lives in the matching .css file
 * inside `@layer controls`, keyed on `data-kind` and `data-state`.
 */
export interface ControlContext {
  send(m: ClientMsg): void
  haptic(): void
}

export interface ControlView {
  el: HTMLElement
  /** Apply a value from the host (shared state across devices). */
  set?(v: Value): void
  /** Apply the game signal named in `def.feedback` (undefined: no game data). */
  signal?(v: Signal | undefined): void
}

export type ControlFactory = (def: Control, ctx: ControlContext) => ControlView
