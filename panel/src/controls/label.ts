import { h } from '../dom'
import type { ControlFactory } from './types'

let counter = 0

/** Section header: tracked caps, hairline, running index. */
export const label: ControlFactory = (def) => {
  counter++
  const el = h('div', { class: 'vfd-hd', 'data-kind': 'label' }, def.label, h('b', {}, String(counter).padStart(2, '0')))
  return { el }
}

export function resetLabelCounter() {
  counter = 0
}
