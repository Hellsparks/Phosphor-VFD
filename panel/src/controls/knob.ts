import { h } from '../dom'
import { outputLabel } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

const SWEEP = 270 // degrees of travel, from 7:30 to 4:30
const START = 135 // angle of value 0, clockwise from 3 o'clock
const TICKS = 27
const DRAG_PX = 220 // vertical drag for full travel

const polar = (deg: number, r: number) => {
  const a = (deg * Math.PI) / 180
  return [50 + r * Math.cos(a), 50 + r * Math.sin(a)]
}

/**
 * Rotary dial bound to an axis. Drag up/right to increase. Relative drag, so
 * touching the knob never makes the value jump.
 */
export const knob: ControlFactory = (def, ctx) => {
  const el = shell(def, 'div')
  el.setAttribute('role', 'slider')
  el.setAttribute('aria-valuemin', '0')
  el.setAttribute('aria-valuemax', '100')

  const ns = 'http://www.w3.org/2000/svg'
  const svg = document.createElementNS(ns, 'svg')
  svg.setAttribute('viewBox', '0 0 100 100')
  svg.setAttribute('class', 'vfd-dial')
  const ticks: SVGLineElement[] = []
  for (let i = 0; i < TICKS; i++) {
    const deg = START + (SWEEP * i) / (TICKS - 1)
    const [x1, y1] = polar(deg, 44)
    const [x2, y2] = polar(deg, i % 13 === 0 ? 36 : 39)
    const t = document.createElementNS(ns, 'line')
    t.setAttribute('x1', String(x1))
    t.setAttribute('y1', String(y1))
    t.setAttribute('x2', String(x2))
    t.setAttribute('y2', String(y2))
    t.setAttribute('class', 'vfd-tick')
    ticks.push(t)
    svg.append(t)
  }
  const cap = document.createElementNS(ns, 'circle')
  cap.setAttribute('cx', '50')
  cap.setAttribute('cy', '50')
  cap.setAttribute('r', '28')
  cap.setAttribute('class', 'vfd-cap')
  const needle = document.createElementNS(ns, 'line')
  needle.setAttribute('class', 'vfd-needle')
  svg.append(cap, needle)

  const readout = h('span', { class: 'vfd-readout' })
  el.append(readout, svg, h('span', { class: 'vfd-lbl' }, def.label), h('span', { class: 'vfd-out' }, outputLabel(def.output)))

  let value = def.initial ?? 0
  let pending = false
  let drag: { id: number; x: number; y: number; v: number } | null = null

  const render = () => {
    const deg = START + SWEEP * value
    const [x1, y1] = polar(deg, 10)
    const [x2, y2] = polar(deg, 26)
    needle.setAttribute('x1', String(x1))
    needle.setAttribute('y1', String(y1))
    needle.setAttribute('x2', String(x2))
    needle.setAttribute('y2', String(y2))
    const lit = Math.round(value * (TICKS - 1))
    ticks.forEach((t, i) => t.setAttribute('data-lit', i <= lit ? '1' : '0'))
    const pct = Math.round(value * 100)
    readout.textContent = String(pct).padStart(3, '0')
    el.setAttribute('aria-valuenow', String(pct))
  }
  const flush = () => {
    pending = false
    ctx.send({ t: 'axis', id: def.id, v: value })
  }
  svg.addEventListener('pointerdown', (e) => {
    if (drag) return
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, v: value }
    try { svg.setPointerCapture(e.pointerId) } catch { /* synthetic pointer */ }
    e.preventDefault()
    ctx.haptic()
    el.dataset.state = 'active'
  })
  svg.addEventListener('pointermove', (e) => {
    if (!drag || e.pointerId !== drag.id) return
    const delta = (drag.y - e.clientY + (e.clientX - drag.x)) / DRAG_PX
    const v = Math.min(1, Math.max(0, drag.v + delta))
    if (v === value) return
    // a light tick every 5 %
    if (Math.floor(v * 20) !== Math.floor(value * 20)) ctx.haptic()
    value = v
    render()
    if (!pending) {
      pending = true
      requestAnimationFrame(flush)
    }
  })
  const end = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.id) return
    drag = null
    delete el.dataset.state
  }
  svg.addEventListener('pointerup', end)
  svg.addEventListener('pointercancel', end)
  render()
  return {
    el,
    set(v) {
      if (drag || typeof v !== 'number') return
      value = v
      render()
    },
  }
}
