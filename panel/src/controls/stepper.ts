import { h, onPress } from '../dom'
import { outputLabel, type HatDir } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

/** Minus / plus pair. Each side holds its output while pressed (dirs.down, dirs.up). */
export const stepper: ControlFactory = (def, ctx) => {
  const el = shell(def, 'div')
  const side = (dir: HatDir, text: string) => {
    const pad = h('button', { class: 'vfd-step', 'data-dir': dir, type: 'button' }, text)
    if (!def.dirs?.[dir]) pad.setAttribute('disabled', '')
    onPress(
      pad,
      () => {
        pad.dataset.state = 'pressed'
        ctx.haptic()
        ctx.send({ t: 'dir', id: def.id, dir, down: true })
      },
      () => {
        delete pad.dataset.state
        ctx.send({ t: 'dir', id: def.id, dir, down: false })
      },
    )
    return pad
  }
  el.append(
    side('down', '−'),
    h('span', { class: 'vfd-step-mid' },
      h('span', { class: 'vfd-lbl' }, def.label),
      h('span', { class: 'vfd-out' }, outputLabel(def.dirs?.down, true), ' / ', outputLabel(def.dirs?.up, true))),
    side('up', '+'),
  )
  return { el }
}
