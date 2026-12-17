import { h, onPress } from '../dom'
import type { Control, Signal, Value } from '../types'
import { lit } from './feedback'
import { outTag, shell } from './common'
import type { ControlContext, ControlFactory, ControlView } from './types'

/**
 * What a runtime component gets besides `def`: the usual `send` and `haptic`,
 * plus the panel's helpers, so a component file needs no imports.
 */
export interface ComponentContext extends ControlContext {
  h: typeof h
  shell: typeof shell
  outTag: typeof outTag
  onPress: typeof onPress
  lit: typeof lit
  /** Tap `dirs[dir]` (or `output` when dir is omitted) once. */
  tap(dir?: 'up' | 'down' | 'left' | 'right'): void
  /** Tap a list of dirs in order, one at a time (like the power triangle). */
  sequence(steps: ('up' | 'down' | 'left' | 'right' | 'output')[], tapMs?: number, gapMs?: number): void
}

/** A component file's default export. */
export type Component = (def: Control, ctx: ComponentContext) => ControlView

// one load per component per module load; `bust` changes when the module is (re)loaded
const cache = new Map<string, Promise<Component>>()
let bust = Date.now()

/** Forget loaded components, e.g. when the host sends a module again. */
export function reloadComponents() {
  cache.clear()
  bust = Date.now()
  document.querySelectorAll('style[data-component]').forEach((s) => s.remove())
}

function load(name: string): Promise<Component> {
  let p = cache.get(name)
  if (!p) {
    // stylesheet in the controls layer, so skins and module themes still win
    const style = document.createElement('style')
    style.dataset.component = name
    style.textContent = `@import url('/components/${name}.css?t=${bust}') layer(controls);`
    document.head.append(style)
    p = import(/* @vite-ignore */ `/components/${name}.js?t=${bust}`).then((m) => {
      if (typeof m.default !== 'function') throw new Error('no default export')
      return m.default as Component
    })
    cache.set(name, p)
  }
  return p
}

/**
 * Wrapper for a runtime component. The wrapper is what the canvas positions;
 * the component's own element fills it once its file has loaded.
 */
export const custom: ControlFactory = (def, ctx) => {
  const el = h('div', { class: 'vfd-custom', 'data-kind': 'custom', 'data-component': def.component, 'data-id': def.id })
  let inner: ControlView | null = null
  let lastValue: Value | undefined
  let lastSignal: Signal | undefined
  let hasSignal = false

  const timers: number[] = []
  const press = (dir: string | undefined, down: boolean) =>
    !dir || dir === 'output' ? ctx.send({ t: 'press', id: def.id, down }) : ctx.send({ t: 'dir', id: def.id, dir: dir as 'up', down })
  const cctx: ComponentContext = {
    ...ctx,
    h,
    shell,
    outTag,
    onPress,
    lit,
    tap(dir) {
      press(dir, true)
      timers.push(window.setTimeout(() => press(dir, false), 45))
    },
    sequence(steps, tapMs = 45, gapMs = 70) {
      timers.splice(0).forEach(clearTimeout)
      steps.forEach((s, i) => {
        const at = i * (tapMs + gapMs)
        timers.push(window.setTimeout(() => press(s, true), at))
        timers.push(window.setTimeout(() => press(s, false), at + tapMs))
      })
    },
  }

  if (!def.component) {
    el.append(h('span', { class: 'vfd-custom-err' }, 'NO COMPONENT'))
    return { el }
  }
  el.append(h('span', { class: 'vfd-custom-err' }, def.component.toUpperCase()))
  load(def.component)
    .then((make) => {
      inner = make(def, cctx)
      el.replaceChildren(inner.el)
      if (lastValue !== undefined) inner.set?.(lastValue)
      if (hasSignal) inner.signal?.(lastSignal)
    })
    .catch((e: unknown) => {
      el.dataset.state = 'error'
      el.replaceChildren(h('span', { class: 'vfd-custom-err' }, `${def.component}: ${e instanceof Error ? e.message : 'failed to load'}`))
    })

  return {
    el,
    set(v) {
      lastValue = v
      inner?.set?.(v)
    },
    signal(v) {
      lastSignal = v
      hasSignal = true
      inner?.signal?.(v)
    },
  }
}
