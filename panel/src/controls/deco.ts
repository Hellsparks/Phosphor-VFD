import { h } from '../dom'
import type { ControlFactory } from './types'

/**
 * Decoration, never pressable. `shape`: `frame` (outlined panel with a header
 * tab showing the label), `rule` (hairline with a centre tick) or `hatch`
 * (striped plate). Put deco controls first in a page so they sit behind the rest.
 */
export const deco: ControlFactory = (def) => {
  const shape = def.shape ?? 'frame'
  const el = h('div', { class: 'vfd-deco', 'data-kind': 'deco', 'data-shape': shape, 'aria-hidden': 'true' })
  if (shape === 'frame' && def.label) el.append(h('span', { class: 'vfd-deco-tab' }, def.label), h('span', { class: 'vfd-deco-pip' }))
  return { el }
}
