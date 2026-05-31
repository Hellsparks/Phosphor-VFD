import type { SchelmModule } from './types/schelm.js'

const modules = new Map<string, SchelmModule>()
let activeViewId: string | null = null

// ── Seed module ────────────────────────────────────────────────────────────
// Loaded at startup so the controller immediately has something to render.
const SEED: SchelmModule = {
  format: 1,
  id: 'seed-quick-flight',
  name: 'Quick Flight',
  author: 'phosphor-vfd',
  version: '1.0.0',
  canvas: { width: 1024, height: 600 },
  items: [
    // ── Flight section ──────────────────────────────────────────────────────
    { id: 'lbl-flight', type: 'label', rect: { x: 20, y: 16, w: 200, h: 28 }, text: 'FLIGHT' },

    { id: 'gear', type: 'button', rect: { x: 20, y: 56, w: 170, h: 130 }, label: 'Landing Gear',
      binding: { scAction: 'v_toggle_landing_system', fallbackKeys: ['n'], activation: 'tap' } },

    { id: 'lights', type: 'toggle', rect: { x: 206, y: 56, w: 170, h: 130 }, label: 'Lights',
      binding: { scAction: 'v_lights', fallbackKeys: ['l'], activation: 'tap' } },

    { id: 'boost', type: 'hold', rect: { x: 392, y: 56, w: 170, h: 130 }, label: 'Boost',
      binding: { scAction: 'v_afterburner', fallbackKeys: ['shift'], activation: 'hold' } },

    { id: 'quantum', type: 'button', rect: { x: 578, y: 56, w: 170, h: 130 }, label: 'Quantum',
      binding: { scAction: 'v_invoke_quantum_travel', fallbackKeys: ['b'], activation: 'tap' } },

    { id: 'scan', type: 'button', rect: { x: 764, y: 56, w: 215, h: 130 }, label: 'Scan Mode',
      binding: { scAction: 'v_toggle_scan_mode', fallbackKeys: ['tab'], activation: 'tap' } },

    // ── Power section ───────────────────────────────────────────────────────
    { id: 'lbl-power', type: 'label', rect: { x: 20, y: 204, w: 200, h: 28 }, text: 'POWER' },

    { id: 'pwr-eng', type: 'slider', rect: { x: 20, y: 244, w: 100, h: 320 }, label: 'Engines',
      binding: { scActionMin: 'v_power_decrease_engines', scActionMax: 'v_power_increase_engines',
                 fallbackKeys: ['f6'], step: 'tap' } },

    { id: 'pwr-wep', type: 'slider', rect: { x: 136, y: 244, w: 100, h: 320 }, label: 'Weapons',
      binding: { scActionMin: 'v_power_decrease_weapons', scActionMax: 'v_power_increase_weapons',
                 fallbackKeys: ['f5'], step: 'tap' } },

    { id: 'pwr-shld', type: 'slider', rect: { x: 252, y: 244, w: 100, h: 320 }, label: 'Shields',
      binding: { scActionMin: 'v_power_decrease_shields', scActionMax: 'v_power_increase_shields',
                 fallbackKeys: ['f7'], step: 'tap' } },

    // ── Misc section ────────────────────────────────────────────────────────
    { id: 'lbl-misc', type: 'label', rect: { x: 400, y: 204, w: 200, h: 28 }, text: 'MISC' },

    { id: 'flight-ready', type: 'button', rect: { x: 400, y: 244, w: 170, h: 130 }, label: 'Flight Ready',
      binding: { scAction: 'v_flightready', fallbackKeys: ['r'], activation: 'tap' } },

    { id: 'vtol', type: 'toggle', rect: { x: 586, y: 244, w: 170, h: 130 }, label: 'VTOL',
      binding: { scAction: 'v_toggle_vtol', fallbackKeys: ['k'], activation: 'tap' } },

    { id: 'cruise', type: 'toggle', rect: { x: 772, y: 244, w: 207, h: 130 }, label: 'Cruise Control',
      binding: { scAction: 'v_toggle_cruise_control', fallbackKeys: ['c'], activation: 'tap' } },
  ],
}

modules.set(SEED.id, SEED)
activeViewId = SEED.id

// ── Public API ──────────────────────────────────────────────────────────────

export function listModules() {
  return [...modules.values()].map(({ id, name, author, version }) => ({ id, name, author, version }))
}

export function getModule(id: string): SchelmModule | undefined {
  return modules.get(id)
}

export function addModule(mod: SchelmModule): void {
  modules.set(mod.id, mod)
}

export function getActiveViewId(): string | null {
  return activeViewId
}

export function setActiveViewId(id: string): void {
  activeViewId = id
}
