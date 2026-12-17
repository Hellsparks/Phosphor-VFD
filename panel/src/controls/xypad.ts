import { h } from '../dom'
import type { HatDir } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

const TAP_MS = 45
const GAP_MS = 70
const NAMES: Record<HatDir, string> = { up: 'FRONT', down: 'BACK', left: 'LEFT', right: 'RIGHT' }

/**
 * Taps along one axis to move from the centre to v (-1..1): positive goes to
 * `pos`, negative to `neg`. A whole side is `steps` taps.
 */
export function axisTaps(v: number, steps: number, neg: HatDir, pos: HatDir): HatDir[] {
  const n = Math.round(Math.abs(v) * steps)
  return Array.from({ length: n }, () => (v > 0 ? pos : neg))
}

/**
 * Two-way split on a square, such as shield faces. Drag the marker; on
 * release the panel taps reset (`output`) once, then up/down and left/right
 * toward the marker. The square shows where the taps land.
 */
export const xypad: ControlFactory = (def, ctx) => {
  const steps = def.steps ?? 4
  const el = shell(def, 'div')
  el.setAttribute('role', 'group')

  const field = h('div', { class: 'vfd-xy' })
  const mark = h('span', { class: 'vfd-xy-mark' })
  const ghost = h('span', { class: 'vfd-xy-ghost' })
  field.append(
    h('span', { class: 'vfd-xy-axis', 'data-axis': 'x' }),
    h('span', { class: 'vfd-xy-axis', 'data-axis': 'y' }),
    ...(['up', 'down', 'left', 'right'] as HatDir[]).map((d) => h('span', { class: 'vfd-xy-name', 'data-dir': d }, NAMES[d])),
    ghost,
    mark,
  )
  const reset = h('button', { class: 'vfd-tri-reset', type: 'button' }, 'RESET')
  if (def.output.out === 'none') reset.setAttribute('disabled', '')
  el.append(h('span', { class: 'vfd-lbl' }, def.label), field, reset)

  // x: -1 left … 1 right; y: -1 down (back) … 1 up (front)
  let pos = { x: 0, y: 0 }
  let sent = pos
  const place = (e: HTMLElement, p: { x: number; y: number }) => {
    e.style.left = `${50 + p.x * 50}%`
    e.style.top = `${50 - p.y * 50}%`
  }
  const render = () => {
    place(mark, pos)
    place(ghost, sent)
  }

  let queue: (HatDir | 'reset')[] = []
  let timer = 0
  let down: HatDir | 'reset' | null = null
  const send = (k: HatDir | 'reset', d: boolean) =>
    k === 'reset' ? ctx.send({ t: 'press', id: def.id, down: d }) : ctx.send({ t: 'dir', id: def.id, dir: k, down: d })
  const pump = () => {
    timer = 0
    if (down) {
      send(down, false)
      down = null
      if (queue.length) timer = window.setTimeout(pump, GAP_MS)
      else delete el.dataset.state
      return
    }
    const next = queue.shift()
    if (!next) return void delete el.dataset.state
    down = next
    send(next, true)
    timer = window.setTimeout(pump, TAP_MS)
  }
  const run = (seq: (HatDir | 'reset')[]) => {
    queue = seq
    el.dataset.state = 'sending'
    if (!timer) pump()
  }

  const apply = () => {
    const xs = axisTaps(pos.x, steps, 'left', 'right')
    const ys = axisTaps(pos.y, steps, 'down', 'up')
    const seq: (HatDir | 'reset')[] = def.output.out !== 'none' ? ['reset'] : []
    for (let i = 0; i < Math.max(xs.length, ys.length); i++) {
      if (ys[i]) seq.push(ys[i])
      if (xs[i]) seq.push(xs[i])
    }
    sent = { x: (Math.sign(pos.x) * xs.length) / steps, y: (Math.sign(pos.y) * ys.length) / steps }
    pos = sent
    render()
    run(seq)
  }

  let drag: number | null = null
  const at = (e: PointerEvent) => {
    const r = field.getBoundingClientRect()
    const c = (v: number) => Math.max(-1, Math.min(1, v))
    return { x: c(((e.clientX - r.left) / r.width) * 2 - 1), y: c(1 - ((e.clientY - r.top) / r.height) * 2) }
  }
  field.addEventListener('pointerdown', (e) => {
    if (drag !== null) return
    drag = e.pointerId
    try { field.setPointerCapture(e.pointerId) } catch { /* synthetic pointer */ }
    e.preventDefault()
    ctx.haptic()
    el.dataset.state = 'active'
    pos = at(e)
    render()
  })
  field.addEventListener('pointermove', (e) => {
    if (e.pointerId !== drag) return
    const n = at(e)
    const q = (v: number) => Math.round(v * steps)
    if (q(n.x) !== q(pos.x) || q(n.y) !== q(pos.y)) ctx.haptic()
    pos = n
    render()
  })
  const end = (e: PointerEvent) => {
    if (e.pointerId !== drag) return
    drag = null
    apply()
  }
  field.addEventListener('pointerup', end)
  field.addEventListener('pointercancel', end)
  reset.addEventListener('click', () => {
    ctx.haptic()
    pos = sent = { x: 0, y: 0 }
    render()
    run(['reset'])
  })

  render()
  return { el }
}
