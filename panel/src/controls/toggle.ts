import { h, onPress } from '../dom'
import { outTag, shell } from './common'
import { lit, type Lit } from './feedback'
import type { ControlFactory } from './types'

/** How long a flip may wait for the game to agree before the switch falls back. */
const GAME_GRACE_MS = 1500

/**
 * Latching switch with a lamp bar. Rockers use the same logic with an OFF/ON strip.
 * With `feedback`, the game is the truth: a flip shows at once, and if the game
 * has not followed after a moment the switch returns to what the game says.
 */
export const toggle: ControlFactory = (def, ctx) => {
  const el = shell(def)
  let on = (def.initial ?? 0) >= 0.5
  let game: Lit = 'unknown'
  let waiting: number | undefined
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
    if (def.feedback) el.dataset.game = waiting ? 'pending' : game
  }
  const fromGame = () => {
    if (game === 'on' || game === 'off') on = game === 'on'
  }
  onPress(
    el,
    () => {
      on = !on
      ctx.haptic()
      ctx.send({ t: 'toggle', id: def.id, on })
      if (def.feedback && game !== 'unknown') {
        clearTimeout(waiting)
        waiting = window.setTimeout(() => {
          waiting = undefined
          fromGame()
          render()
        }, GAME_GRACE_MS)
      }
      render()
    },
    () => {},
  )
  render()
  return {
    el,
    set(v) {
      // Game state wins over the host's latch memory once the game talks.
      if (def.feedback && game !== 'unknown') return
      on = v === true
      render()
    },
    signal(v) {
      if (!def.feedback) return
      const before = game
      game = lit(def.feedback, v)
      if (waiting && game !== before && game !== 'busy') {
        clearTimeout(waiting)
        waiting = undefined
      }
      if (!waiting) fromGame()
      render()
    },
  }
}
