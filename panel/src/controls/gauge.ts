import { h } from '../dom'
import { shell } from './common'
import { gauge as read } from './feedback'
import type { Signal } from '../types'
import type { ControlFactory } from './types'

const SEGMENTS = 20

/** Segmented bar with a readout, driven by a numeric game signal. */
export const gauge: ControlFactory = (def) => {
  const el = shell(def, 'div')
  el.setAttribute('role', 'meter')
  const segs = Array.from({ length: SEGMENTS }, () => h('i'))
  const readout = h('span', { class: 'vfd-readout' }, '---')
  el.append(
    h('span', { class: 'vfd-hdr' }, h('span', { class: 'vfd-lbl' }, def.label), readout),
    h('span', { class: 'vfd-bar' }, ...segs),
  )
  const view = {
    el,
    signal(v: Signal | undefined) {
      const fb = def.feedback ?? { signal: '' }
      const { fill, text } = read(fb, v)
      const lit = Math.round(fill * SEGMENTS)
      segs.forEach((s, i) => (s.dataset.lit = i < lit ? '1' : '0'))
      readout.textContent = text
      el.dataset.state = v === undefined ? 'unknown' : fill <= 0.15 ? 'low' : 'ok'
      el.setAttribute('aria-valuenow', String(Math.round(fill * 100)))
    },
  }
  view.signal(undefined)
  return view
}
