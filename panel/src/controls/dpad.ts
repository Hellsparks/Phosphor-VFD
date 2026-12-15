import { h, onPress } from '../dom'
import type { HatDir } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

const NAMES: Record<HatDir, string> = { up: 'FWD', down: 'AFT', left: 'PORT', right: 'STBD' }

/** Four independent pads around a centre plate. Each pad captures its own pointer. */
export const dpad: ControlFactory = (def, ctx) => {
  const el = shell(def, 'div')
  for (const dir of ['up', 'left', 'right', 'down'] as HatDir[]) {
    const pad = h('button', { class: 'vfd-pad', 'data-dir': dir, type: 'button' }, NAMES[dir])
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
    el.append(pad)
  }
  el.append(h('span', { class: 'vfd-plate' }, def.label))
  return { el }
}
