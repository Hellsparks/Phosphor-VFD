import { controls, reloadComponents, resetLabelCounter, type ControlView } from './controls'
import { h } from './dom'
import type { Link, LinkState } from './net'
import type { Module, Page, Rect, ServerMsg, Signal, Value } from './types'

const LOG_LINES = 6

/** The MFD: bezel with soft keys, screen with header, scaled stage and log strip. */
export class Panel {
  readonly root: HTMLElement
  private module?: Module
  private state: Record<string, Value> = {}
  private pageIndex = 0
  private views = new Map<string, ControlView>()
  /** Game signals from the host, and the views that show each one. */
  private signals: Record<string, Signal> = {}
  private watchers = new Map<string, ControlView[]>()
  private gameText = h('span', { class: 'vfd-game', hidden: true })
  private stage = h('div', { class: 'vfd-stage' })
  private canvas = h('div', { class: 'vfd-canvas' })
  private topKeys = h('nav', { class: 'vfd-keys', 'aria-label': 'Pages' })
  private title = h('span', { class: 'vfd-title' })
  private sub = h('span', { class: 'vfd-sub' })
  private outName = h('span', { class: 'vfd-meta' })
  private signal = h('span', { class: 'vfd-signal', 'aria-hidden': 'true' }, h('i'), h('i'), h('i'), h('i'))
  private linkText = h('span', { class: 'vfd-link' })
  private log = h('footer', { class: 'vfd-log' })
  private overlay = h('div', { class: 'vfd-overlay', hidden: true })

  constructor(private link: Link) {
    const bottom = h(
      'nav',
      { class: 'vfd-keys', 'aria-label': 'Panel' },
      this.key('◀ PAGE', () => this.go(-1)),
      this.key('PAGE ▶', () => this.go(1)),
      this.key('FULL', () => toggleFullscreen()),
      this.key('LINK', () => this.toggleInfo()),
    )
    const header = h(
      'header',
      { class: 'vfd-head' },
      this.title,
      this.sub,
      h('span', { class: 'vfd-spacer' }),
      this.gameText,
      this.outName,
      this.signal,
      this.linkText,
    )
    this.stage.append(this.canvas)
    const screen = h('div', { class: 'vfd-screen' }, header, this.stage, this.log, this.overlay)
    this.root = h('div', { class: 'vfd-bezel' }, this.topKeys, screen, bottom)
    new ResizeObserver(() => this.layout()).observe(this.stage)
  }

  private key(text: string, fn: () => void, active = false) {
    const b = h('button', { class: 'vfd-key', type: 'button', 'data-active': active ? '1' : undefined }, text)
    b.addEventListener('click', fn)
    return b
  }

  onMessage(m: ServerMsg) {
    switch (m.t) {
      case 'welcome':
        this.module = m.module
        this.state = m.state
        this.outName.textContent = m.output.toUpperCase()
        this.signals = m.signals ?? {}
        this.setGame(m.game ?? 'off')
        if (m.module.skin) this.root.dataset.skin = m.module.skin
        else delete this.root.dataset.skin
        this.pageIndex = Math.min(this.pageIndex, m.module.pages.length - 1)
        this.build()
        break
      case 'module': {
        reloadComponents()
        // Swap in place: keep the page you are on (by id) and fullscreen.
        const pageId = this.page()?.id
        this.module = m.module
        this.state = m.state
        if (m.module.skin) this.root.dataset.skin = m.module.skin
        else delete this.root.dataset.skin
        const i = m.module.pages.findIndex((p) => p.id === pageId)
        this.pageIndex = i >= 0 ? i : Math.min(this.pageIndex, m.module.pages.length - 1)
        this.build()
        this.pushLog(`MODULE ${m.module.name.toUpperCase()}`)
        break
      }
      case 'state':
        this.state[m.id] = m.value
        this.views.get(m.id)?.set?.(m.value)
        break
      case 'signals':
        for (const [k, v] of Object.entries(m.values)) {
          this.signals[k] = v
          for (const view of this.watchers.get(k) ?? []) view.signal?.(v)
        }
        for (const k of m.gone ?? []) {
          delete this.signals[k]
          for (const view of this.watchers.get(k) ?? []) view.signal?.(undefined)
        }
        break
      case 'game':
        this.setGame(m.state)
        break
      case 'fired':
        this.pushLog(m.label)
        break
      case 'error':
        this.pushLog(`ERR ${m.msg}`)
        break
    }
  }

  private pendingShown = false

  /** Header tag for the Star Citizen link; hidden while telemetry is off. */
  private setGame(state: string) {
    this.root.dataset.game = state
    this.gameText.hidden = state === 'off'
    const text: Record<string, string> = {
      live: 'SC LIVE',
      mock: 'SC MOCK',
      waiting: 'SC WAIT',
      searching: 'SC ----',
      'no-game': 'SC ----',
    }
    this.gameText.textContent = text[state] ?? 'SC ----'
  }

  onLink(s: LinkState) {
    this.root.dataset.link = s
    if (s === 'pending') {
      this.pendingShown = true
      this.overlay.replaceChildren(
        h('div', { class: 'vfd-hd' }, 'AWAITING APPROVAL', h('b', {}, '00')),
        h('p', {}, `DEVICE ID  ${this.link.pendingId.toUpperCase()}`),
        h('p', {}, 'ACCEPT THIS DEVICE IN THE HOST APP (DEVICES PAGE).'),
        h('p', {}, 'YOU ONLY HAVE TO DO THIS ONCE.'),
      )
      this.overlay.hidden = false
    } else if (this.pendingShown && s === 'linked') {
      this.pendingShown = false
      this.overlay.hidden = true
    }
    const rtt = Math.round(this.link.rttMs)
    const bars = s !== 'linked' ? 0 : rtt < 20 ? 4 : rtt < 50 ? 3 : rtt < 120 ? 2 : 1
    this.signal.dataset.bars = String(bars)
    this.linkText.textContent =
      s === 'linked' ? `LINK ${String(rtt).padStart(2, '0')}MS` : s === 'denied' ? 'REJECTED' : s === 'pending' ? 'AWAITING HOST' : s === 'lost' ? 'NO LINK' : 'LINKING'
  }

  private go(delta: number) {
    if (!this.module) return
    const n = this.module.pages.length
    this.pageIndex = (this.pageIndex + delta + n) % n
    this.build()
  }

  private page(): Page | undefined {
    return this.module?.pages[this.pageIndex]
  }

  /** Phone layout when the stage is narrow and the page has one. */
  private layoutFor(p: Page): { canvas: { w: number; h: number }; rect: (id: string, r: Rect) => Rect | undefined } {
    const narrow = this.stage.clientWidth < 640 && this.stage.clientHeight > this.stage.clientWidth
    if (narrow && p.phone) {
      const ph = p.phone
      return { canvas: ph.canvas, rect: (id) => ph.rects[id] }
    }
    return { canvas: p.canvas, rect: (_, r) => r }
  }

  private mode = ''

  private build() {
    const m = this.module
    const p = this.page()
    if (!m || !p) return
    this.title.textContent = m.name.toUpperCase()
    this.sub.textContent = `// ${p.short} · ${p.name.toUpperCase()}`
    this.topKeys.replaceChildren(
      ...m.pages.map((pg, i) => this.key(pg.short, () => ((this.pageIndex = i), this.build()), i === this.pageIndex)),
    )
    const lay = this.layoutFor(p)
    this.mode = lay.canvas === p.canvas ? 'wide' : 'phone'
    this.canvas.style.width = `${lay.canvas.w}px`
    this.canvas.style.height = `${lay.canvas.h}px`
    this.canvas.replaceChildren()
    this.views.clear()
    this.watchers.clear()
    resetLabelCounter()
    const ctx = { send: this.link.send.bind(this.link), haptic }
    for (const c of p.controls) {
      const r = lay.rect(c.id, c.rect)
      if (!r) continue
      // a kind this panel build does not know (a newer host) or a control that throws
      // must not blank the whole page: show a box and keep going
      let view: ControlView
      try {
        const make = controls[c.kind]
        if (!make) throw new Error(`unknown kind ${c.kind}; reload the panel`)
        view = make(c, ctx)
      } catch (e) {
        console.error(c.id, e)
        view = controls.custom({ ...c, kind: 'custom', component: undefined }, ctx)
        view.el.replaceChildren(Object.assign(document.createElement('span'), {
          className: 'vfd-custom-err',
          textContent: `${c.label ?? c.id}: ${e instanceof Error ? e.message : 'failed'}`,
        }))
        view.el.dataset.state = 'error'
      }
      Object.assign(view.el.style, { left: `${r.x}px`, top: `${r.y}px`, width: `${r.w}px`, height: `${r.h}px` })
      const v = this.state[c.id]
      if (v !== undefined) view.set?.(v)
      this.views.set(c.id, view)
      if (c.feedback) {
        const sig = c.feedback.signal
        this.watchers.set(sig, [...(this.watchers.get(sig) ?? []), view])
        view.signal?.(this.signals[sig])
      }
      this.canvas.append(view.el)
    }
    this.layout()
  }

  /** Scale the fixed-size canvas to fit the stage, centred. */
  private layout() {
    const p = this.page()
    if (!p) return
    const lay = this.layoutFor(p)
    const wantMode = lay.canvas === p.canvas ? 'wide' : 'phone'
    if (wantMode !== this.mode) return this.build()
    const sw = this.stage.clientWidth
    const sh = this.stage.clientHeight
    const s = Math.min(sw / lay.canvas.w, sh / lay.canvas.h)
    const x = (sw - lay.canvas.w * s) / 2
    const y = (sh - lay.canvas.h * s) / 2
    this.canvas.style.transform = `translate(${x}px, ${y}px) scale(${s})`
  }

  private pushLog(text: string) {
    this.log.prepend(h('span', {}, '> ', text))
    while (this.log.childElementCount > LOG_LINES) this.log.lastElementChild?.remove()
  }

  private toggleInfo() {
    if (!this.overlay.hidden) {
      this.overlay.hidden = true
      return
    }
    this.overlay.replaceChildren(
      h('div', { class: 'vfd-hd' }, 'LINK STATUS', h('b', {}, '00')),
      h('p', {}, `HOST     ${location.host}`),
      h('p', {}, `STATE    ${this.link.state.toUpperCase()}`),
      h('p', {}, `LATENCY  ${Math.round(this.link.rttMs)} MS`),
      h('p', {}, `SECURE   ${window.isSecureContext ? 'YES (HTTPS)' : 'NO (HTTP: no install, no wake lock)'}`),
      h('p', {}, `OUTPUT   ${this.outName.textContent}`),
      h('p', {}, `GAME     ${(this.root.dataset.game ?? 'off').toUpperCase()} · ${Object.keys(this.signals).length} SIGNALS`),
    )
    this.overlay.hidden = false
  }
}

function haptic() {
  navigator.vibrate?.(8)
}

function toggleFullscreen() {
  if (document.fullscreenElement) void document.exitFullscreen()
  else void document.documentElement.requestFullscreen?.({ navigationUI: 'hide' }).catch(() => {})
}
