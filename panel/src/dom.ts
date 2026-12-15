type Attrs = Record<string, string | number | boolean | undefined>

/** Tiny element builder. Strings become text nodes, so labels are never parsed as HTML. */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Attrs = {},
  ...children: (Node | string | null | undefined | false)[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === false) continue
    if (k === 'class') el.className = String(v)
    else el.setAttribute(k, v === true ? '' : String(v))
  }
  for (const c of children) {
    if (c === null || c === undefined || c === false) continue
    el.append(typeof c === 'string' ? document.createTextNode(c) : c)
  }
  return el
}

/**
 * Momentary press handling with pointer capture: the release always arrives,
 * even if the finger slides off or the browser cancels the gesture.
 */
export function onPress(el: HTMLElement, down: (e: PointerEvent) => void, up: () => void) {
  let active: number | null = null
  el.addEventListener('pointerdown', (e) => {
    if (active !== null) return
    active = e.pointerId
    try { el.setPointerCapture(e.pointerId) } catch { /* synthetic or already released */ }
    e.preventDefault()
    down(e)
  })
  const end = (e: PointerEvent) => {
    if (e.pointerId !== active) return
    active = null
    up()
  }
  el.addEventListener('pointerup', end)
  el.addEventListener('pointercancel', end)
  el.addEventListener('lostpointercapture', end)
  el.addEventListener('contextmenu', (e) => e.preventDefault())
}
