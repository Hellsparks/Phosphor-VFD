import { h, onPress } from '../dom'
import { outTag, shell } from './common'
import type { ControlFactory } from './types'

/** Momentary tap. Also used for holds, which add the HOLD tag and send the release. */
export const button: ControlFactory = (def, ctx) => {
  const el = shell(def)
  if (def.kind === 'hold') el.append(h('span', { class: 'vfd-tag' }, 'HOLD'))
  el.append(h('span', { class: 'vfd-lbl' }, def.label), outTag(def))
  onPress(
    el,
    () => {
      el.dataset.state = 'pressed'
      ctx.haptic()
      ctx.send({ t: 'press', id: def.id, down: true })
    },
    () => {
      delete el.dataset.state
      ctx.send({ t: 'press', id: def.id, down: false })
    },
  )
  return { el }
}
