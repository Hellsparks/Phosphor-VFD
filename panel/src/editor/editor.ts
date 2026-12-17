import { controls, resetLabelCounter } from '../controls'
import { h } from '../dom'
import type { Link, LinkState } from '../net'
import type { Control, ControlKind, Feedback, HatDir, Module, ModuleInfo, Output, Page, ServerMsg, Signal } from '../types'
import { outputLabel } from '../types'
import { SKIN_NAMES, SKINS } from '../skins'
import {
  AXES, BUILTIN_ID, DIRS, GRID, KINDS, KNOWN_SIGNALS, clampRect, clone, defaultFeedback, defaultOutput, isAxisKind,
  isGameOnly, newControl, nextFreeButton, parseKeys, problems, snap, takesFeedback, uniqueId, usesDirs,
} from './model'

type Field = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement
const UNDO_MAX = 80

/**
 * Layout editor. Renders controls with the same factories as the live panel,
 * so what you see is what the tablet shows. Saves through the host, which
 * validates before anything is written.
 */
export class Editor {
  readonly root: HTMLElement
  private mod?: Module
  private library: ModuleInfo[] = []
  private activeId = ''
  private pageIdx = 0
  private sel: string | null = null
  private undo: string[] = []
  private redo: string[] = []
  private dirty = false
  private scale = 1

  private pageKeys = h('nav', { class: 'ed-pages' })
  private moduleSelect = h('select', { class: 'ed-in' })
  private stage = h('div', { class: 'ed-stage' })
  private canvas = h('div', { class: 'ed-canvas' })
  private inspector = h('aside', { class: 'ed-insp' })
  private status = h('span', { class: 'ed-status' })
  private linkText = h('span', { class: 'vfd-link' })

  constructor(private link: Link) {
    const palette = h('aside', { class: 'ed-pal' },
      h('div', { class: 'vfd-hd' }, 'ADD', h('b', {}, '01')),
      ...KINDS.map((k) => {
        const b = h('button', { class: 'ed-btn', type: 'button', 'data-kind': k }, k.toUpperCase())
        b.addEventListener('click', () => this.add(k))
        return b
      }),
      h('p', { class: 'ed-hint' }, 'Drag to move, corner to resize. Arrow keys nudge, Shift for 1 px. Del removes, Ctrl+D duplicates, Ctrl+Z undoes.'))

    this.moduleSelect.addEventListener('change', () => this.open(this.moduleSelect.value))
    const bar = h('header', { class: 'ed-bar' },
      h('span', { class: 'vfd-title' }, 'EDITOR'),
      this.moduleSelect,
      this.pageKeys,
      h('span', { class: 'vfd-spacer' }),
      this.status,
      this.btn('UNDO', () => this.doUndo()),
      this.btn('SAVE', () => this.save(false)),
      this.btn('SAVE + USE', () => this.save(true), 'cta'),
      this.linkText)

    this.stage.append(this.canvas)
    this.root = h('div', { class: 'ed' }, bar, h('div', { class: 'ed-body' }, palette, this.stage, this.inspector), this.signalList)
    this.renderSignalList()
    new ResizeObserver(() => this.fit()).observe(this.stage)
    this.stage.addEventListener('pointerdown', (e) => {
      if (e.target === this.stage || e.target === this.canvas) this.select(null)
    })
    window.addEventListener('keydown', (e) => this.key(e))
    window.addEventListener('beforeunload', (e) => this.dirty && e.preventDefault())
  }

  private btn(text: string, fn: () => void, state = '') {
    const b = h('button', { class: 'ed-btn', type: 'button', 'data-state': state || undefined }, text)
    b.addEventListener('click', fn)
    return b
  }

  onLink(s: LinkState) {
    this.linkText.textContent = s === 'linked' ? 'LINKED' : s.toUpperCase()
    if (s === 'linked') this.link.send({ t: 'list_modules' })
  }

  onMessage(m: ServerMsg) {
    switch (m.t) {
      case 'welcome':
        this.signals = m.signals ?? {}
        this.gameState = m.game ?? 'off'
        if (!this.mod) this.load(m.module)
        break
      case 'signals': {
        const fresh = Object.keys(m.values).some((k) => !(k in this.signals))
        Object.assign(this.signals, m.values)
        for (const k of m.gone ?? []) delete this.signals[k]
        if (fresh) this.renderSignalList()
        break
      }
      case 'game':
        this.gameState = m.state
        break
      case 'modules':
        this.library = m.modules
        this.activeId = m.active
        this.renderModuleSelect()
        break
      case 'module_data':
        this.load(m.module)
        break
      case 'saved':
        this.dirty = false
        this.flash(`SAVED ${m.id.toUpperCase()}`)
        this.link.send({ t: 'list_modules' })
        break
      case 'error':
        this.flash(m.msg.toUpperCase(), true)
        break
    }
  }

  /** Latest game signals, for the picker and the canvas preview. */
  private signals: Record<string, Signal> = {}
  private gameState = 'off'
  private signalList = h('datalist', { id: 'ed-signals' })

  private renderSignalList() {
    const names = [...new Set([...KNOWN_SIGNALS, ...Object.keys(this.signals)])].sort()
    this.signalList.replaceChildren(...names.map((n) => h('option', { value: n })))
  }

  private flash(msg: string, warn = false) {
    this.status.textContent = msg
    this.status.dataset.warn = warn ? '1' : ''
  }

  private renderModuleSelect() {
    const cur = this.mod?.id
    this.moduleSelect.replaceChildren(
      ...this.library.map((m) => h('option', { value: m.id, selected: m.id === cur }, `${m.name}${m.id === this.activeId ? ' (active)' : ''}`)),
    )
    if (cur && !this.library.some((m) => m.id === cur)) {
      this.moduleSelect.prepend(h('option', { value: cur, selected: true }, `${this.mod!.name} (unsaved)`))
    }
  }

  private open(id: string) {
    if (this.dirty && !confirm('Discard unsaved changes?')) return this.renderModuleSelect()
    this.link.send({ t: 'get_module', id })
  }

  /** Start editing. The built-in module is copied so it is never overwritten. */
  private load(m: Module) {
    const mod = clone(m)
    if (mod.id === BUILTIN_ID) {
      mod.id = 'my-flight-deck'
      mod.name = `${mod.name} (mine)`
    }
    this.mod = mod
    this.pageIdx = 0
    this.sel = null
    this.undo = []
    this.redo = []
    this.dirty = m.id !== mod.id
    this.renderModuleSelect()
    this.render()
  }

  private get page(): Page {
    return this.mod!.pages[this.pageIdx]
  }

  private get selected(): Control | undefined {
    return this.sel ? this.page.controls.find((c) => c.id === this.sel) : undefined
  }

  /** Call before every change so it can be undone. */
  private snapshot() {
    this.undo.push(JSON.stringify(this.mod))
    if (this.undo.length > UNDO_MAX) this.undo.shift()
    this.redo = []
    this.dirty = true
  }

  private doUndo() {
    const prev = this.undo.pop()
    if (!prev || !this.mod) return
    this.redo.push(JSON.stringify(this.mod))
    this.mod = JSON.parse(prev)
    this.pageIdx = Math.min(this.pageIdx, this.mod!.pages.length - 1)
    if (this.sel && !this.selected) this.sel = null
    this.render()
  }

  private doRedo() {
    const next = this.redo.pop()
    if (!next || !this.mod) return
    this.undo.push(JSON.stringify(this.mod))
    this.mod = JSON.parse(next)
    this.render()
  }

  private save(activate: boolean) {
    if (!this.mod) return
    const p = problems(this.mod)
    if (p.length) return this.flash(p[0].toUpperCase(), true)
    if (this.mod.id === BUILTIN_ID) return this.flash('CHANGE THE MODULE ID FIRST', true)
    this.flash('SAVING ...')
    this.link.send({ t: 'save_module', module: this.mod, activate })
  }

  // ---------- canvas ----------

  render() {
    if (!this.mod) return
    const m = this.mod
    this.pageKeys.replaceChildren(
      ...m.pages.map((p, i) => {
        const b = h('button', { class: 'vfd-key', type: 'button', 'data-active': i === this.pageIdx ? '1' : undefined }, p.short)
        b.addEventListener('click', () => { this.pageIdx = i; this.sel = null; this.render() })
        return b
      }),
      this.btnKey('+', () => this.addPage()),
    )
    if (m.skin) this.root.dataset.skin = m.skin
    else delete this.root.dataset.skin
    this.renderCanvas()
    this.renderInspector()
  }

  private btnKey(text: string, fn: () => void) {
    const b = h('button', { class: 'vfd-key', type: 'button' }, text)
    b.addEventListener('click', fn)
    return b
  }

  private renderCanvas() {
    const p = this.page
    this.canvas.style.width = `${p.canvas.w}px`
    this.canvas.style.height = `${p.canvas.h}px`
    this.canvas.replaceChildren()
    resetLabelCounter()
    const ctx = { send: () => {}, haptic: () => {} }
    for (const c of p.controls) {
      const view = controls[c.kind](c, ctx)
      if (c.initial !== undefined && c.kind !== 'label') view.set?.(isAxisKind(c.kind) ? c.initial : c.initial >= 0.5)
      if (c.feedback) view.signal?.(this.signals[c.feedback.signal])
      view.el.classList.add('ed-ctl')
      const item = h('div', { class: 'ed-item', 'data-id': c.id, 'data-sel': c.id === this.sel ? '1' : undefined })
      this.place(item, c)
      const grip = h('i', { class: 'ed-grip' })
      item.append(view.el, grip)
      this.dragging(item, c, false)
      this.dragging(grip, c, true)
      this.canvas.append(item)
    }
    this.fit()
  }

  private place(el: HTMLElement, c: Control) {
    Object.assign(el.style, { left: `${c.rect.x}px`, top: `${c.rect.y}px`, width: `${c.rect.w}px`, height: `${c.rect.h}px` })
  }

  /** Move (or resize from the grip) with pointer capture, snapping to the grid. */
  private dragging(el: HTMLElement, c: Control, resize: boolean) {
    el.addEventListener('pointerdown', (e) => {
      e.stopPropagation()
      e.preventDefault()
      if (this.sel !== c.id) this.select(c.id)
      const start = { x: e.clientX, y: e.clientY, r: { ...c.rect } }
      let moved = false
      try { el.setPointerCapture(e.pointerId) } catch { /* synthetic */ }
      const item = this.canvas.querySelector<HTMLElement>(`.ed-item[data-id="${CSS.escape(c.id)}"]`)!
      const move = (ev: PointerEvent) => {
        const dx = (ev.clientX - start.x) / this.scale
        const dy = (ev.clientY - start.y) / this.scale
        if (!moved && Math.abs(dx) + Math.abs(dy) < 3) return
        if (!moved) { this.snapshot(); moved = true }
        const r = resize
          ? { ...start.r, w: snap(start.r.w + dx), h: snap(start.r.h + dy) }
          : { ...start.r, x: snap(start.r.x + dx), y: snap(start.r.y + dy) }
        c.rect = clampRect(r, this.page.canvas)
        this.place(item, c)
        this.renderRectFields()
      }
      const up = () => {
        el.removeEventListener('pointermove', move)
        el.removeEventListener('pointerup', up)
        el.removeEventListener('pointercancel', up)
        if (moved) this.renderCanvas()
      }
      el.addEventListener('pointermove', move)
      el.addEventListener('pointerup', up)
      el.addEventListener('pointercancel', up)
    })
  }

  private fit() {
    if (!this.mod) return
    const p = this.page
    const sw = this.stage.clientWidth - 24
    const sh = this.stage.clientHeight - 24
    this.scale = Math.min(sw / p.canvas.w, sh / p.canvas.h)
    const x = (this.stage.clientWidth - p.canvas.w * this.scale) / 2
    const y = (this.stage.clientHeight - p.canvas.h * this.scale) / 2
    this.canvas.style.transform = `translate(${x}px, ${y}px) scale(${this.scale})`
  }

  private select(id: string | null) {
    this.sel = id
    this.canvas.querySelectorAll<HTMLElement>('.ed-item').forEach((el) => {
      if (el.dataset.id === id) el.dataset.sel = '1'
      else delete el.dataset.sel
    })
    this.renderInspector()
  }

  // ---------- commands ----------

  private add(kind: ControlKind) {
    if (!this.mod) return
    this.snapshot()
    const sel = this.selected
    const at = sel ? { x: sel.rect.x + GRID * 2, y: sel.rect.y + sel.rect.h + GRID } : undefined
    const c = newControl(this.mod, this.page, kind, at)
    this.page.controls.push(c)
    this.sel = c.id
    this.render()
  }

  private duplicate() {
    const c = this.selected
    if (!c || !this.mod) return
    this.snapshot()
    const d = clone(c)
    d.id = uniqueId(this.mod, c.id)
    d.rect = clampRect({ ...c.rect, x: c.rect.x + GRID * 2, y: c.rect.y + GRID * 2 }, this.page.canvas)
    if (d.output.out === 'joy_button') d.output = { ...d.output, button: nextFreeButton(this.mod) }
    this.page.controls.push(d)
    this.sel = d.id
    this.render()
  }

  private remove() {
    const c = this.selected
    if (!c) return
    this.snapshot()
    this.page.controls = this.page.controls.filter((x) => x !== c)
    if (this.page.phone) delete this.page.phone.rects[c.id]
    this.sel = null
    this.render()
  }

  private addPage() {
    if (!this.mod) return
    this.snapshot()
    const n = this.mod.pages.length + 1
    const ids = new Set(this.mod.pages.map((p) => p.id))
    let id = `page${n}`
    while (ids.has(id)) id += 'x'
    this.mod.pages.push({ id, name: `Page ${n}`, short: `P${n}`, canvas: { ...this.page.canvas }, controls: [] })
    this.pageIdx = this.mod.pages.length - 1
    this.sel = null
    this.render()
  }

  private removePage() {
    if (!this.mod || this.mod.pages.length < 2) return this.flash('A MODULE NEEDS AT LEAST ONE PAGE', true)
    if (this.page.controls.length && !confirm(`Delete page ${this.page.name} and its ${this.page.controls.length} controls?`)) return
    this.snapshot()
    this.mod.pages.splice(this.pageIdx, 1)
    this.pageIdx = Math.max(0, this.pageIdx - 1)
    this.render()
  }

  private test(output: Output | undefined, delay: number) {
    if (!output || output.out === 'none') return
    this.link.send({ t: 'test', output, delay_ms: delay })
    this.flash(delay ? `FIRING ${outputLabel(output)} IN ${delay / 1000} S` : `FIRED ${outputLabel(output)}`)
  }

  private key(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement).tagName
    if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return
    const mod = e.ctrlKey || e.metaKey
    if (mod && e.key.toLowerCase() === 'z') { e.preventDefault(); return e.shiftKey ? this.doRedo() : this.doUndo() }
    if (mod && e.key.toLowerCase() === 'y') { e.preventDefault(); return this.doRedo() }
    if (mod && e.key.toLowerCase() === 's') { e.preventDefault(); return this.save(false) }
    const c = this.selected
    if (!c) return
    if (mod && e.key.toLowerCase() === 'd') { e.preventDefault(); return this.duplicate() }
    if (e.key === 'Delete' || e.key === 'Backspace') { e.preventDefault(); return this.remove() }
    const step = e.shiftKey ? 1 : GRID
    const d = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key]
    if (d) {
      e.preventDefault()
      this.snapshot()
      c.rect = clampRect({ ...c.rect, x: c.rect.x + d[0], y: c.rect.y + d[1] }, this.page.canvas)
      this.renderCanvas()
      this.renderRectFields()
    }
  }

  // ---------- inspector ----------

  private rectFields: Record<string, HTMLInputElement> = {}

  private renderRectFields() {
    const c = this.selected
    if (!c) return
    for (const k of ['x', 'y', 'w', 'h'] as const) {
      const f = this.rectFields[k]
      if (f && document.activeElement !== f) f.value = String(c.rect[k])
    }
  }

  /** A labelled field that snapshots, applies and re-renders on change. */
  private field(label: string, input: Field, apply: (v: string) => void, full = false) {
    input.classList.add('ed-in')
    input.addEventListener('change', () => {
      this.snapshot()
      apply(input.value)
      this.render()
    })
    return h('label', { class: full ? 'ed-f ed-full' : 'ed-f' }, h('span', {}, label), input)
  }

  private text(v: string, attrs: Record<string, string> = {}) {
    return h('input', { type: 'text', value: v, spellcheck: 'false', ...attrs })
  }

  private num(v: number, min: number, max: number, step = 1) {
    return h('input', { type: 'number', value: String(v), min: String(min), max: String(max), step: String(step) })
  }

  private choice<T extends string>(v: T, options: readonly T[], labels?: Record<string, string>) {
    return h('select', {}, ...options.map((o) => h('option', { value: o, selected: o === v }, labels?.[o] ?? (o ? o.toUpperCase() : 'NONE'))))
  }

  private renderInspector() {
    if (!this.mod) return
    const c = this.selected
    this.inspector.replaceChildren(...(c ? this.controlInspector(c) : this.pageInspector()))
  }

  private pageInspector(): Node[] {
    const m = this.mod!
    const p = this.page
    return [
      h('div', { class: 'vfd-hd' }, 'MODULE', h('b', {}, '02')),
      h('div', { class: 'ed-grid' },
        this.field('NAME', this.text(m.name), (v) => (m.name = v), true),
        this.field('ID', this.text(m.id), (v) => (m.id = v.trim().toLowerCase().replace(/[^a-z0-9_-]+/g, '-'))),
        this.field('VERSION', this.text(m.version), (v) => (m.version = v)),
        this.field('AUTHOR', this.text(m.author), (v) => (m.author = v)),
        this.field('SKIN', this.choice(m.skin ?? '', SKINS, SKIN_NAMES), (v) => (m.skin = v || undefined))),
      h('div', { class: 'vfd-hd' }, 'PAGE', h('b', {}, '03')),
      h('div', { class: 'ed-grid' },
        this.field('NAME', this.text(p.name), (v) => (p.name = v), true),
        this.field('SOFT KEY', this.text(p.short, { maxlength: '4' }), (v) => (p.short = v.toUpperCase().slice(0, 4))),
        this.field('WIDTH', this.num(p.canvas.w, 320, 4000, GRID), (v) => this.resizeCanvas(+v, p.canvas.h)),
        this.field('HEIGHT', this.num(p.canvas.h, 320, 4000, GRID), (v) => this.resizeCanvas(p.canvas.w, +v))),
      this.btn('DELETE PAGE', () => this.removePage()),
      h('p', { class: 'ed-hint' }, p.phone
        ? 'This page also has a phone layout. Controls added here only show on tablets until the phone layout is edited.'
        : 'Pick a control to edit it, or add one from the left.'),
    ]
  }

  private resizeCanvas(w: number, hgt: number) {
    const p = this.page
    const need = p.controls.reduce((a, c) => ({ w: Math.max(a.w, c.rect.x + c.rect.w), h: Math.max(a.h, c.rect.y + c.rect.h) }), { w: 0, h: 0 })
    p.canvas = { w: Math.max(snap(w), need.w, 320), h: Math.max(snap(hgt), need.h, 320) }
  }

  private controlInspector(c: Control): Node[] {
    const kinds = KINDS
    this.rectFields = {
      x: this.num(c.rect.x, 0, this.page.canvas.w, 1),
      y: this.num(c.rect.y, 0, this.page.canvas.h, 1),
      w: this.num(c.rect.w, GRID * 2, this.page.canvas.w, 1),
      h: this.num(c.rect.h, GRID * 2, this.page.canvas.h, 1),
    }
    const rectField = (k: 'x' | 'y' | 'w' | 'h') =>
      this.field(k.toUpperCase(), this.rectFields[k], (v) => (c.rect = clampRect({ ...c.rect, [k]: +v || 0 }, this.page.canvas)))

    const out: Node[] = [
      h('div', { class: 'vfd-hd' }, c.kind.toUpperCase(), h('b', {}, '02')),
      h('div', { class: 'ed-grid' },
        this.field('LABEL', this.text(c.label), (v) => (c.label = v), true),
        this.field('ID', this.text(c.id), (v) => this.rename(c, v)),
        this.field('KIND', this.choice(c.kind, kinds), (v) => this.changeKind(c, v as ControlKind)),
        rectField('x'), rectField('y'), rectField('w'), rectField('h')),
    ]

    if (takesFeedback(c.kind)) out.push(...this.feedbackEditor(c))

    if (c.kind !== 'label' && c.kind !== 'deco' && !isGameOnly(c.kind)) {
      out.push(h('div', { class: 'vfd-hd' }, 'OUTPUT', h('b', {}, '03')))
      if (usesDirs(c.kind)) {
        const dirs = c.kind === 'stepper' ? (['down', 'up'] as HatDir[]) : DIRS
        for (const dir of dirs) {
          const name = c.kind === 'stepper' ? (dir === 'down' ? 'MINUS' : 'PLUS') : dir.toUpperCase()
          out.push(h('div', { class: 'ed-sub' }, name), this.outputEditor(c.dirs?.[dir], (o) => {
            c.dirs = { ...c.dirs, [dir]: o }
            if (o.out === 'none') delete c.dirs[dir]
          }, false))
        }
      } else {
        out.push(this.outputEditor(c.output, (o) => (c.output = o), isAxisKind(c.kind)))
      }
      const extra = h('div', { class: 'ed-grid' })
      if (c.kind === 'toggle' || c.kind === 'rocker') {
        extra.append(
          this.field('MODE', this.choice(c.latch ?? 'latch', ['latch', 'pulse'] as const, { latch: 'HOLD WHILE ON', pulse: 'TAP ON CHANGE' }), (v) => (c.latch = v as 'latch' | 'pulse')),
          this.field('STARTS', this.choice((c.initial ?? 0) >= 0.5 ? 'on' : 'off', ['off', 'on'] as const), (v) => (c.initial = v === 'on' ? 1 : 0)))
      }
      if (isAxisKind(c.kind)) {
        extra.append(this.field('START %', this.num(Math.round((c.initial ?? 0) * 100), 0, 100), (v) => (c.initial = Math.min(1, Math.max(0, +v / 100)))))
      }
      if (c.kind === 'button' || c.kind === 'hold' || c.kind === 'toggle') {
        extra.append(this.field('ACCENT', this.choice(c.accent ?? '', ['', 'warn'], { '': 'NORMAL', warn: 'AMBER' }), (v) => (c.accent = v || undefined)))
      }
      if (extra.childElementCount) out.push(extra)

      const testOut = usesDirs(c.kind) ? Object.values(c.dirs ?? {})[0] : c.output
      out.push(
        h('div', { class: 'vfd-hd' }, 'BIND', h('b', {}, '04')),
        h('div', { class: 'ed-row' },
          this.btn('TEST NOW', () => this.test(testOut, 0)),
          this.btn('TEST IN 3 S', () => this.test(testOut, 3000), 'cta')),
        h('p', { class: 'ed-hint' }, 'TEST IN 3 S: click, switch to the game, click the bind field. The input arrives after the countdown.'))
    }

    out.push(h('div', { class: 'ed-row' },
      this.btn('DUPLICATE', () => this.duplicate()),
      this.btn('DELETE', () => this.remove())))
    return out
  }

  /** GAME section: which signal the control shows, and how to read it. */
  private feedbackEditor(c: Control): Node[] {
    const fb: Feedback = c.feedback ?? { signal: '' }
    const set = (patch: Partial<Feedback>) => {
      const next = { ...fb, ...patch }
      for (const k of ['on', 'busy', 'warn'] as const) if (!next[k]?.length) delete next[k]
      if (!next.unit) delete next.unit
      if (!next.max) delete next.max
      c.feedback = next.signal.trim() ? next : isGameOnly(c.kind) ? { signal: '' } : undefined
    }
    const list = (v?: string[]) => (v ?? []).join(', ')
    const parse = (v: string) => v.split(',').map((x) => x.trim().toLowerCase()).filter(Boolean)
    const sig = this.text(fb.signal, { list: 'ed-signals', placeholder: c.kind === 'gauge' ? 'fuel' : 'gear' })
    const grid = h('div', { class: 'ed-grid' }, this.field('SIGNAL', sig, (v) => set({ signal: v.trim() }), true))
    if (c.kind === 'gauge') {
      grid.append(
        this.field('FULL AT', this.num(fb.max ?? 1, 0, 1e9, 0.01), (v) => set({ max: +v > 0 ? +v : undefined })),
        this.field('UNIT', this.text(fb.unit ?? '', { placeholder: '% or M/S' }), (v) => set({ unit: v.trim() || undefined })))
    } else {
      grid.append(
        this.field('ON WHEN', this.text(list(fb.on), { placeholder: 'deployed' }), (v) => set({ on: parse(v) }), true),
        this.field('BLINK WHEN', this.text(list(fb.busy), { placeholder: 'deploying, retracting' }), (v) => set({ busy: parse(v) }), true),
        this.field('AMBER WHEN', this.text(list(fb.warn), { placeholder: 'critical' }), (v) => set({ warn: parse(v) }), true))
    }
    const now = fb.signal ? this.signals[fb.signal] : undefined
    const live = this.gameState === 'off'
      ? 'Game link is off on the host.'
      : now === undefined ? `No value for this signal right now (game: ${this.gameState}).` : `Now: ${String(now)}`
    return [
      h('div', { class: 'vfd-hd' }, 'GAME', h('b', {}, 'SC')),
      grid,
      h('p', { class: 'ed-hint' }, c.kind === 'toggle' || c.kind === 'rocker'
        ? 'With a signal the switch follows the game, and each flip sends one tap. Leave empty for a plain switch. ' + live
        : 'Text values match by name, e.g. deployed. Empty ON WHEN means true, non-zero or any value but off. ' + live),
    ]
  }

  private rename(c: Control, v: string) {
    const id = v.trim().toLowerCase().replace(/[^a-z0-9_-]+/g, '-')
    if (!id || id === c.id) return
    const taken = this.mod!.pages.some((p) => p.controls.some((x) => x.id === id))
    if (taken) return this.flash(`ID ${id.toUpperCase()} IS TAKEN`, true)
    for (const p of this.mod!.pages) {
      if (p.phone?.rects[c.id]) {
        p.phone.rects[id] = p.phone.rects[c.id]
        delete p.phone.rects[c.id]
      }
    }
    c.id = id
    this.sel = id
  }

  private changeKind(c: Control, kind: ControlKind) {
    const wasAxis = isAxisKind(c.kind)
    const hadDirs = usesDirs(c.kind)
    c.kind = kind
    if (isAxisKind(kind) !== wasAxis || usesDirs(kind) !== hadDirs || kind === 'label' || kind === 'deco') {
      Object.assign(c, defaultOutput(this.mod!, kind))
      if (!usesDirs(kind)) delete c.dirs
    }
    if (kind === 'toggle' || kind === 'rocker') c.latch ??= 'latch'
    // shapes are per kind: button/hold/toggle outlines, deco styles
    if (kind === 'deco' ? !['frame', 'rule', 'hatch'].includes(c.shape ?? 'frame') : !['button', 'hold', 'toggle'].includes(kind)) delete c.shape
    if (isGameOnly(kind)) {
      Object.assign(c, defaultOutput(this.mod!, kind))
      delete c.dirs
      c.feedback ??= defaultFeedback(kind)
    } else if (!takesFeedback(kind)) delete c.feedback
    if (c.output.out === 'none' && !isGameOnly(kind) && kind !== 'label' && kind !== 'deco' && !usesDirs(kind)) Object.assign(c, defaultOutput(this.mod!, kind))
  }

  /** Output type + its fields. Axis-only for sliders and knobs, digital otherwise. */
  private outputEditor(o: Output | undefined, set: (o: Output) => void, analog: boolean): HTMLElement {
    const m = this.mod!
    const cur = o ?? { out: 'none' as const }
    const types = analog ? (['axis'] as const) : (['joy_button', 'keys', 'hat', 'none'] as const)
    const names: Record<string, string> = { joy_button: 'JOYSTICK BUTTON', keys: 'KEYS', hat: 'HAT', axis: 'AXIS', none: 'NOTHING' }
    const box = h('div', { class: 'ed-grid ed-out' })
    const typeSel = this.choice(cur.out as string, types as readonly string[], names)
    box.append(this.field('TYPE', typeSel, (v) => {
      if (v === cur.out) return
      if (v === 'joy_button') set({ out: 'joy_button', device: 1, button: nextFreeButton(m) })
      else if (v === 'keys') set({ out: 'keys', keys: [] })
      else if (v === 'hat') set({ out: 'hat', device: 1, hat: 1, dir: 'up' })
      else if (v === 'axis') set({ out: 'axis', device: 1, axis: 'z' })
      else set({ out: 'none' })
    }, true))
    switch (cur.out) {
      case 'joy_button':
        box.append(
          this.field('BUTTON', this.num(cur.button, 1, 128), (v) => set({ ...cur, button: Math.min(128, Math.max(1, Math.round(+v) || 1)) })),
          this.field('DEVICE', this.num(cur.device ?? 1, 1, 16), (v) => set({ ...cur, device: Math.min(16, Math.max(1, Math.round(+v) || 1)) })),
          this.btn('NEXT FREE', () => { this.snapshot(); set({ ...cur, button: nextFreeButton(m) }); this.render() }))
        break
      case 'axis':
        box.append(
          this.field('AXIS', this.choice(cur.axis, AXES), (v) => set({ ...cur, axis: v as typeof cur.axis })),
          this.field('INVERT', this.choice(cur.invert ? 'yes' : 'no', ['no', 'yes'] as const), (v) => set({ ...cur, invert: v === 'yes' })))
        break
      case 'hat':
        box.append(
          this.field('HAT', this.num(cur.hat ?? 1, 1, 4), (v) => set({ ...cur, hat: Math.min(4, Math.max(1, Math.round(+v) || 1)) })),
          this.field('DIR', this.choice(cur.dir, DIRS), (v) => set({ ...cur, dir: v as HatDir })))
        break
      case 'keys':
        box.append(this.field('KEYS', this.text(cur.keys.join('+'), { placeholder: 'lalt+d' }), (v) => set({ out: 'keys', keys: parseKeys(v) }), true))
        break
    }
    return box
  }
}
