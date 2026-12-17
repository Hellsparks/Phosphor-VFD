import { h } from '../dom'
import { outputLabel, type Control } from '../types'

/** Root element every control shares: kind, output type and accent as data attributes. */
export function shell(def: Control, tag: 'button' | 'div' = 'button'): HTMLElement {
  return h(tag, {
    class: 'vfd-ctl',
    'data-kind': def.kind,
    'data-out': def.output?.out ?? 'none',
    'data-accent': def.accent,
    'data-shape': def.shape,
    'data-id': def.id,
    type: tag === 'button' ? 'button' : undefined,
    'aria-label': def.label,
  })
}

export function outTag(def: Control): HTMLElement {
  return h('span', { class: 'vfd-out' }, outputLabel(def.output))
}
