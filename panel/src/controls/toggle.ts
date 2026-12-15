import { h, onPress } from '../dom'
import { outTag, shell } from './common'
import type { ControlFactory } from './types'

/** Latching switch with a lamp bar. Rockers use the same logic with an OFF/ON strip. */
export const toggle: ControlFactory = (def, ctx) => {
  const el = shell(def)
  let on = (def.initial ?? 0) >= 0.5
  if (def.kind === 'rocker') {
    el.append(
      h('span', { class: 'vfd-lbl' }, def.label),
      h('span', { class: 'vfd-rocker' }, h('span', { 'data-pos': 'off' }, 'OFF'), h('span', { 'data-pos': 'on' }, 'ON')),
    )
  } else {
    el.append(h('span', { class: 'vfd-lamp' }), h('span', { class: 'vfd-lbl' }, def.label), outTag(def))
  }
  const render = () => {
    el.dataset.state = on ? 'on' : 'off'
    el.setAttribute('aria-pressed', String(on))
  }
  onPress(
    el,
    () => {
      on = !on
      render()
      ctx.haptic()
      ctx.send({ t: 'toggle', id: def.id, on })
    },
    () => {},
  )
  render()
  return {
    el,
    set(v) {
      on = v === true
      render()
    },
  }
}
