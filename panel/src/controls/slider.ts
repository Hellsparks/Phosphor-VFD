import { h } from '../dom'
import { outputLabel } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

const SEGMENTS = 20

/**
 * Segmented vertical fader. Drag anywhere on the track: the value follows the
 * finger. Sends at most once per animation frame.
 */
export const slider: ControlFactory = (def, ctx) => {
  const el = shell(def, 'div')
  el.setAttribute('role', 'slider')
  el.setAttribute('aria-valuemin', '0')
  el.setAttribute('aria-valuemax', '100')
  const readout = h('span', { class: 'vfd-readout' })
  const track = h('div', { class: 'vfd-track' })
  const segs: HTMLElement[] = []
  for (let i = 0; i < SEGMENTS; i++) {
    const s = h('i', { class: 'vfd-seg' })
    segs.push(s)
    track.prepend(s) // first segment at the bottom
  }
  el.append(readout, track, h('span', { class: 'vfd-lbl' }, def.label), h('span', { class: 'vfd-out' }, outputLabel(def.output)))

  let value = def.initial ?? 0
  let pending = false
  let dragging: number | null = null

  const render = () => {
    const lit = Math.round(value * SEGMENTS)
    segs.forEach((s, i) => (s.dataset.lit = i < lit ? '1' : '0'))
    const pct = Math.round(value * 100)
    readout.textContent = String(pct).padStart(3, '0')
    el.setAttribute('aria-valuenow', String(pct))
  }
  const flush = () => {
    pending = false
    ctx.send({ t: 'axis', id: def.id, v: value })
  }
  const fromPointer = (e: PointerEvent) => {
    const r = track.getBoundingClientRect()
    const v = 1 - (e.clientY - r.top) / r.height
    value = Math.min(1, Math.max(0, v))
    render()
    if (!pending) {
      pending = true
      requestAnimationFrame(flush)
    }
  }
  track.addEventListener('pointerdown', (e) => {
    if (dragging !== null) return
    dragging = e.pointerId
    try { track.setPointerCapture(e.pointerId) } catch { /* synthetic pointer */ }
    e.preventDefault()
    ctx.haptic()
    el.dataset.state = 'active'
    fromPointer(e)
  })
  track.addEventListener('pointermove', (e) => e.pointerId === dragging && fromPointer(e))
  const end = (e: PointerEvent) => {
    if (e.pointerId !== dragging) return
    dragging = null
    delete el.dataset.state
  }
  track.addEventListener('pointerup', end)
  track.addEventListener('pointercancel', end)
  render()
  return {
    el,
    set(v) {
      if (dragging !== null || typeof v !== 'number') return
      value = v
      render()
    },
  }
}
