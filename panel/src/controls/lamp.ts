import { h } from '../dom'
import { shell } from './common'
import { lit } from './feedback'
import type { Signal } from '../types'
import type { ControlFactory } from './types'

/** Annunciator: label plus a lamp that follows a game signal. Not pressable. */
export const lamp: ControlFactory = (def) => {
  const el = shell(def, 'div')
  el.setAttribute('role', 'status')
  const val = h('span', { class: 'vfd-val' }, '---')
  el.append(h('span', { class: 'vfd-lamp' }), h('span', { class: 'vfd-lbl' }, def.label), val)
  const view = {
    el,
    signal(v: Signal | undefined) {
      const state = def.feedback ? lit(def.feedback, v) : 'unknown'
      el.dataset.state = state
      val.textContent = v === undefined ? '---' : typeof v === 'boolean' ? (v ? 'ON' : 'OFF') : String(v).toUpperCase()
    },
  }
  view.signal(undefined)
  return view
}
