import { h } from '../dom'
import type { Control, HatDir } from '../types'
import { shell } from './common'
import type { ControlFactory } from './types'

/** Corner order: top-left, top-right, bottom. Each corner is one `dirs` entry. */
const CORNERS: HatDir[] = ['left', 'right', 'down']
const FALLBACK = ['WPN', 'SHD', 'ENG']
// triangle in a 100×100 viewBox, point up-side down like the in-game power triangle
const V: [number, number][] = [[8, 12], [92, 12], [50, 88]]
const CENTRE: [number, number] = [(V[0][0] + V[1][0] + V[2][0]) / 3, (V[0][1] + V[1][1] + V[2][1]) / 3]
const TAP_MS = 45 // how long each tap holds the button
const GAP_MS = 70 // pause between taps, so the game sees every one

const NS = 'http://www.w3.org/2000/svg'
const svgEl = (tag: string, attrs: Record<string, string | number>) => {
  const e = document.createElementNS(NS, tag)
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, String(v))
  return e
}

/** Barycentric weights of p in triangle V. */
function weights([x, y]: [number, number]): [number, number, number] {
  const [[x1, y1], [x2, y2], [x3, y3]] = V
  const d = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3)
  const a = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / d
  const b = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / d
  return [a, b, 1 - a - b]
}

/** Clamp to the triangle: drop negative weights and renormalise. */
function clampW(w: [number, number, number]): [number, number, number] {
  const c = w.map((v) => Math.max(0, v)) as [number, number, number]
  const s = c[0] + c[1] + c[2] || 1
  return [c[0] / s, c[1] / s, c[2] / s]
}

const point = (w: [number, number, number]): [number, number] => [
  w[0] * V[0][0] + w[1] * V[1][0] + w[2] * V[2][0],
  w[0] * V[0][1] + w[1] * V[1][1] + w[2] * V[2][1],
]

/**
 * Taps per corner to move the split from the centre (after a reset) to w.
 * Each tap moves the point 1/steps of the way from the centre toward its
 * corner, which takes share from the other two. Writing the move from the
 * centre as a sum of corner pushes a_i >= 0 gives a_i = d_i - min(d), with
 * d = w - 1/3: at most two corners get taps, and a corner itself is
 * `steps` taps (100 %).
 */
export function taps(w: [number, number, number], steps: number): [number, number, number] {
  const d = w.map((v) => v - 1 / 3)
  const lo = Math.min(...d)
  return d.map((v) => Math.round((v - lo) * steps)) as [number, number, number]
}

/** Where the game ends up after those taps, so the dot shows what was sent. */
export function snapped(t: [number, number, number], steps: number): [number, number, number] {
  const a = t.map((n) => n / steps)
  const sum = a[0] + a[1] + a[2]
  return clampW(a.map((ai) => 1 / 3 + ai - sum / 3) as [number, number, number])
}

const WORDS: [RegExp, string][] = [[/weapon/, 'WPN'], [/shield/, 'SHD'], [/engine|thruster/, 'ENG']]

/** Corner tag from its SC action (v_engineering_assignment_weapons_increase → WPN). */
function cornerName(def: Control, dir: HatDir, i: number): string {
  const a = def.sc?.find((s) => s.dir === dir)?.action ?? ''
  return WORDS.find(([re]) => re.test(a))?.[1] ?? FALLBACK[i]
}

/**
 * Three-way split such as the Star Citizen power triangle. Drag the point;
 * on release the panel taps reset (`dirs.up`) once, then each corner the
 * number of times it takes to reach the chosen split.
 */
export const triangle: ControlFactory = (def, ctx) => {
  const steps = def.steps ?? 4
  const el = shell(def, 'div')
  el.setAttribute('role', 'group')

  const svg = svgEl('svg', { viewBox: '-4 -4 108 108', class: 'vfd-tri' }) as SVGSVGElement
  // grid: lines from each corner to the opposite edge's midpoint
  for (let i = 0; i < 3; i++) {
    const [a, b] = [V[(i + 1) % 3], V[(i + 2) % 3]]
    svg.append(svgEl('line', { x1: V[i][0], y1: V[i][1], x2: (a[0] + b[0]) / 2, y2: (a[1] + b[1]) / 2, class: 'vfd-tri-grid' }))
  }
  svg.append(svgEl('polygon', { points: V.map((p) => p.join(',')).join(' '), class: 'vfd-tri-edge' }))
  const shares = svgEl('polygon', { class: 'vfd-tri-share' })
  const ghost = svgEl('circle', { r: 3.2, class: 'vfd-tri-ghost' })
  const dot = svgEl('circle', { r: 5, class: 'vfd-tri-dot' })
  svg.append(shares, ghost, dot)

  const corners = CORNERS.map((dir, i) => {
    const pct = h('b', {}, '33')
    const tag = h('span', { class: 'vfd-tri-corner', 'data-corner': dir }, cornerName(def, dir, i), pct)
    return { tag, pct }
  })
  const reset = h('button', { class: 'vfd-tri-reset', type: 'button' }, 'RESET')
  if (!def.dirs?.up) reset.setAttribute('disabled', '')
  el.append(h('span', { class: 'vfd-lbl' }, def.label), svg, ...corners.map((c) => c.tag), reset)

  let w: [number, number, number] = [1 / 3, 1 / 3, 1 / 3]
  let sent = w
  const render = () => {
    const [x, y] = point(w)
    dot.setAttribute('cx', String(x))
    dot.setAttribute('cy', String(y))
    const [gx, gy] = point(sent)
    ghost.setAttribute('cx', String(gx))
    ghost.setAttribute('cy', String(gy))
    // the share polygon: halfway from the centre toward each corner, scaled by its weight
    shares.setAttribute('points', V.map((p, i) => {
      const k = Math.min(1, w[i] * 1.5)
      return `${CENTRE[0] + (p[0] - CENTRE[0]) * k},${CENTRE[1] + (p[1] - CENTRE[1]) * k}`
    }).join(' '))
    corners.forEach((c, i) => (c.pct.textContent = String(Math.round(w[i] * 100)).padStart(2, '0')))
  }

  // tap queue: one dir at a time, press then release
  let queue: HatDir[] = []
  let timer = 0
  let downDir: HatDir | null = null
  const pump = () => {
    timer = 0
    if (downDir) {
      ctx.send({ t: 'dir', id: def.id, dir: downDir, down: false })
      downDir = null
      if (queue.length) timer = window.setTimeout(pump, GAP_MS)
      else delete el.dataset.state
      return
    }
    const next = queue.shift()
    if (!next) return void delete el.dataset.state
    downDir = next
    ctx.send({ t: 'dir', id: def.id, dir: next, down: true })
    timer = window.setTimeout(pump, TAP_MS)
  }
  const run = (seq: HatDir[]) => {
    queue = seq
    el.dataset.state = 'sending'
    if (!timer) pump()
  }

  const apply = () => {
    const t = taps(w, steps)
    const seq: HatDir[] = def.dirs?.up ? ['up'] : []
    // interleave so the split moves evenly while the taps go out
    for (let n = 0; n < steps; n++) CORNERS.forEach((dir, i) => { if (n < t[i] && def.dirs?.[dir]) seq.push(dir) })
    sent = snapped(t, steps)
    w = sent
    render()
    run(seq)
  }

  let drag: number | null = null
  const toWeights = (e: PointerEvent) => {
    // screen → viewBox, honouring the letterboxing of preserveAspectRatio
    const m = svg.getScreenCTM()
    if (!m) return w
    const { x, y } = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse())
    return clampW(weights([x, y]))
  }
  svg.addEventListener('pointerdown', (e) => {
    if (drag !== null) return
    drag = e.pointerId
    try { svg.setPointerCapture(e.pointerId) } catch { /* synthetic pointer */ }
    e.preventDefault()
    ctx.haptic()
    el.dataset.state = 'active'
    w = toWeights(e)
    render()
  })
  svg.addEventListener('pointermove', (e) => {
    if (e.pointerId !== drag) return
    const n = toWeights(e)
    // a light tick each time a corner's tap count changes
    if (taps(n, steps).some((v, i) => v !== taps(w, steps)[i])) ctx.haptic()
    w = n
    render()
  })
  const end = (e: PointerEvent) => {
    if (e.pointerId !== drag) return
    drag = null
    apply()
  }
  svg.addEventListener('pointerup', end)
  svg.addEventListener('pointercancel', end)
  reset.addEventListener('click', () => {
    ctx.haptic()
    w = [1 / 3, 1 / 3, 1 / 3]
    sent = w
    render()
    run(['up'])
  })

  render()
  return { el }
}
