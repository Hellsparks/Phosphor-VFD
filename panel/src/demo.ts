/**
 * Demo mode for the GitHub Pages site (`npm run build:demo`). A fake host runs
 * in the page: it answers like the real server, makes up ship data like
 * `VFD_TELEMETRY=mock`, and keeps saved modules in localStorage. Nothing is
 * sent anywhere.
 */
import flightDeck from '../../modules/flight-deck.json'
import './demo.css'
import { h } from './dom'
import { Link, type LinkState } from './net'
import { SKIN_NAMES, SKINS } from './skins'
import type { ClientMsg, Control, Module, ModuleInfo, ServerMsg, Signal, Value } from './types'

const STORE = 'vfd.demo.modules'
const ACTIVE = 'vfd.demo.active'
const BUILTIN = flightDeck as unknown as Module

function saved(): Record<string, Module> {
  try {
    return JSON.parse(localStorage.getItem(STORE) ?? '{}')
  } catch {
    return {}
  }
}

function activeModule(): Module {
  const id = localStorage.getItem(ACTIVE)
  return (id && saved()[id]) || structuredClone(BUILTIN)
}

function controls(m: Module): Control[] {
  return m.pages.flatMap((p) => p.controls)
}

/** Fake ship, roughly like crates/vfd-telemetry/src/mock.rs. */
function ship(t: number, held: Record<string, Signal>): Record<string, Signal> {
  const s = t / 10
  const gearCycle = ['retracted', 'retracted', 'retracted', 'retracted', 'retracted', 'retracted', 'deploying',
    'deployed', 'deployed', 'deployed', 'deployed', 'deployed', 'deployed', 'deployed', 'retracting', 'retracting']
  const v: Record<string, Signal> = {
    ship: 'DEMO_SHIP',
    in_ship: true,
    seated: true,
    gear: gearCycle[Math.floor(t / 10) % 16],
    lights: Math.floor(t / 40) % 2 === 0,
    vtol: 'retracted',
    mode: Math.floor(t / 120) % 2 === 0 ? 'scm' : 'navigation',
    'mode.spooled': Math.floor(t / 120) % 2 === 1,
    'ifcs.coupled': Math.floor(t / 70) % 3 !== 0,
    'ifcs.esp': true,
    'ifcs.cruise': false,
    fuel: 1 - ((s / 600) % 1),
    qfuel: 0.8,
    speed: Math.round(180 + 120 * Math.sin(s / 4)),
    'boost.reserve': 0.5 + 0.5 * Math.sin(s / 7),
    'boost.critical': Math.sin(s / 7) < -0.85,
    hull: 0.92,
    shield: 0.75 + 0.25 * Math.cos(s / 5),
    decoy: Math.max(0, 48 - Math.floor(t / 50)),
    noise: Math.max(0, 20 - Math.floor(t / 90)),
  }
  v.landed = v.gear === 'deployed'
  return { ...v, ...held }
}

class DemoLink extends Link {
  private module = activeModule()
  private values: Record<string, Value> = {}
  private signals: Record<string, Signal> = {}
  /** Switches the pilot flipped: the fake ship follows them for a while. */
  private held: Record<string, Signal> = {}
  private t = 0

  constructor(private deliver: (m: ServerMsg) => void, private stateCb: (s: LinkState) => void) {
    super('', 'demo', 'demo', deliver, stateCb)
  }

  override connect() {
    this.reset()
    this.rttMs = 1
    this.state = 'linked'
    this.stateCb('linked')
    this.signals = ship(0, this.held)
    this.emit({ t: 'welcome', host: 'demo', output: 'demo', module: this.module, state: this.values, signals: this.signals, game: 'mock' })
    window.setInterval(() => this.tick(), 100)
  }

  private emit(m: ServerMsg) {
    queueMicrotask(() => this.deliver(structuredClone(m)))
  }

  private reset() {
    this.values = {}
    for (const c of controls(this.module)) {
      if (c.kind === 'toggle' || c.kind === 'rocker') this.values[c.id] = (c.initial ?? 0) >= 0.5
      if (c.kind === 'slider' || c.kind === 'knob') this.values[c.id] = c.initial ?? 0
    }
  }

  private tick() {
    this.t++
    const next = ship(this.t, this.held)
    const values: Record<string, Signal> = {}
    for (const [k, v] of Object.entries(next)) {
      const r = typeof v === 'number' ? Math.round(v * 1000) / 1000 : v
      if (this.signals[k] !== r) values[k] = r
      this.signals[k] = r
    }
    if (Object.keys(values).length) this.emit({ t: 'signals', values })
  }

  override send(m: ClientMsg) {
    const c = 'id' in m ? controls(this.module).find((x) => x.id === m.id) : undefined
    const label = c?.label.toUpperCase() ?? ''
    switch (m.t) {
      case 'press':
        this.emit({ t: 'fired', label: `${label} ${m.down ? 'DN' : 'UP'}` })
        break
      case 'toggle':
        this.values[m.id] = m.on
        this.emit({ t: 'state', id: m.id, value: m.on })
        this.emit({ t: 'fired', label: `${label} ${m.on ? 'ON' : 'OFF'}` })
        if (c?.feedback) this.follow(c.feedback.signal, m.on)
        break
      case 'axis':
        this.values[m.id] = m.v
        this.emit({ t: 'state', id: m.id, value: m.v })
        break
      case 'dir':
        if (m.down) this.emit({ t: 'fired', label: `${label} ${m.dir.toUpperCase()}` })
        break
      case 'list_modules':
        this.emit({ t: 'modules', active: this.module.id, modules: this.list() })
        break
      case 'get_module':
        this.emit({ t: 'module_data', module: saved()[m.id] ?? structuredClone(BUILTIN) })
        break
      case 'save_module': {
        const mod = m.module
        if (mod.id === BUILTIN.id) mod.id = 'my-flight-deck'
        const all = saved()
        all[mod.id] = mod
        localStorage.setItem(STORE, JSON.stringify(all))
        this.emit({ t: 'saved', id: mod.id })
        if (m.activate) {
          localStorage.setItem(ACTIVE, mod.id)
          this.module = mod
          this.reset()
          this.emit({ t: 'module', module: mod, state: this.values })
        }
        break
      }
      case 'test':
        this.emit({ t: 'fired', label: 'TEST' })
        break
    }
  }

  /** Pretend the game reacts to a switch: the gear takes a moment to move. */
  private follow(signal: string, on: boolean) {
    if (signal === 'gear') {
      this.held.gear = on ? 'deploying' : 'retracting'
      window.setTimeout(() => (this.held.gear = on ? 'deployed' : 'retracted'), 1200)
    } else if (signal === 'ifcs.coupled') {
      this.held[signal] = !on
    } else {
      this.held[signal] = on
    }
  }

  private list(): ModuleInfo[] {
    const info = (m: Module, builtin: boolean): ModuleInfo => ({
      id: m.id, name: m.name, author: m.author, version: m.version,
      pages: m.pages.map((p) => p.name), controls: controls(m).length, builtin,
    })
    return [info(BUILTIN, true), ...Object.values(saved()).map((m) => info(m, false))]
  }
}

/** Thin bar above the demo: what this is, views, skin picker. */
export function demoBar(view: string): HTMLElement {
  const url = new URL(location.href)
  const link = (v: string, text: string) => {
    const u = new URL(url)
    u.searchParams.set('view', v)
    return h('a', { href: u.search, 'data-on': v === view ? '1' : undefined }, text)
  }
  const skin = h('select', { 'aria-label': 'Skin' }, ...SKINS.map((s) => h('option', { value: s, selected: s === (url.searchParams.get('skin') ?? '') }, SKIN_NAMES[s])))
  skin.addEventListener('change', () => {
    url.searchParams.set('skin', skin.value)
    location.search = url.search
  })
  return h('div', { class: 'demo-bar' },
    h('b', {}, 'PHOSPHOR VFD DEMO'),
    h('span', {}, 'Fake ship data, nothing is sent anywhere.'),
    link('panel', 'PANEL'), link('editor', 'EDITOR'), link('styleguide', 'STYLEGUIDE'),
    view === 'panel' ? skin : null,
    h('a', { href: 'https://github.com/Hellsparks/Phosphor-VFD' }, 'GITHUB'))
}

/** Fake host link. `skin` overrides the module's skin on the panel. */
export function demoLink(deliver: (m: ServerMsg) => void, onState: (s: LinkState) => void, skin?: string): Link {
  return new DemoLink((m) => {
    if (skin !== undefined && (m.t === 'welcome' || m.t === 'module')) m.module.skin = skin || undefined
    deliver(m)
  }, onState)
}
