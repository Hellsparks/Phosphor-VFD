import { controls } from './controls'
import { h } from './dom'
import { SKINS } from './skins'
import type { Control, ControlKind, Output, Signal, Value } from './types'

/**
 * Living style page at /styleguide. Renders every control kind in each state
 * and every skin, offline. Use it to check CSS changes before shipping.
 */
const rect = { x: 0, y: 0, w: 1, h: 1 }
const joy = (button: number): Output => ({ out: 'joy_button', device: 1, button })

type Sample = { def: Control; w: number; hgt: number; states: { name: string; value?: Value; pressed?: boolean; signal?: Signal | null }[] }

function sample(kind: ControlKind, label: string, output: Output, w: number, hgt: number, extra: Partial<Control> = {}, states: Sample['states'] = [{ name: 'idle' }]): Sample {
  return { def: { id: `${kind}-${label}`, kind, label, rect, output, ...extra }, w, hgt, states }
}

const SAMPLES: Sample[] = [
  sample('button', 'REQ LAND', joy(8), 150, 74, {}, [{ name: 'idle' }, { name: 'pressed', pressed: true }]),
  sample('hold', 'BOOST', joy(10), 150, 74, { accent: 'warn' }, [{ name: 'idle' }, { name: 'pressed', pressed: true }]),
  sample('toggle', 'GEAR', joy(4), 150, 74, {}, [{ name: 'off', value: false }, { name: 'on', value: true }]),
  sample('toggle', 'DOORS', { out: 'keys', keys: ['lalt', 'd'] }, 150, 74, { latch: 'pulse' }, [{ name: 'keys', value: true }]),
  sample('rocker', 'DECOUPLED', joy(16), 200, 56, {}, [{ name: 'off', value: false }, { name: 'on', value: true }]),
  sample('slider', 'THR', { out: 'axis', axis: 'z' }, 74, 260, { initial: 0.6 }, [{ name: '60 %', value: 0.6 }]),
  sample('knob', 'MINING', { out: 'axis', axis: 'dial' }, 130, 160, { initial: 0.35 }, [{ name: '35 %', value: 0.35 }]),
  sample('stepper', 'ZOOM', { out: 'none' }, 220, 64, { dirs: { down: joy(20), up: joy(21) } }),
  sample('dpad', 'SHIELDS', { out: 'none' }, 200, 200, {
    dirs: { up: { out: 'hat', dir: 'up' }, down: { out: 'hat', dir: 'down' }, left: { out: 'hat', dir: 'left' }, right: { out: 'hat', dir: 'right' } },
  }),
  sample('triangle', 'POWER', { out: 'none' }, 300, 280, {
    dirs: { left: joy(30), right: joy(31), down: joy(32), up: joy(33) },
    sc: [
      { map: 'spaceship_power', action: 'v_engineering_assignment_weapons_increase', dir: 'left' },
      { map: 'spaceship_power', action: 'v_engineering_assignment_shields_increase', dir: 'right' },
      { map: 'spaceship_power', action: 'v_engineering_assignment_engine_increase', dir: 'down' },
      { map: 'spaceship_power', action: 'v_engineering_assignment_reset', dir: 'up' },
    ],
  }),
  sample('xypad', 'SHIELDS', joy(40), 240, 260, { dirs: { up: joy(41), down: joy(42), left: joy(43), right: joy(44) } }),
  sample('button', 'RETICLE', joy(45), 180, 70, { shape: 'hex', accent: 'warn' }, [{ name: 'idle' }, { name: 'pressed', pressed: true }]),
  sample('button', 'PREV', joy(46), 150, 90, { shape: 'chevron_left', accent: 'warn' }),
  sample('button', 'NEXT', joy(47), 150, 90, { shape: 'chevron_right', accent: 'warn' }),
  sample('toggle', 'DECOUPLE', joy(48), 140, 60, { shape: 'tab', latch: 'pulse' }, [{ name: 'off', value: false }, { name: 'on', value: true }]),
  sample('button', 'PIN', joy(49), 120, 50, { shape: 'hex' }),
  sample('deco', 'POWER', { out: 'none' }, 300, 200, { shape: 'frame' }),
  sample('deco', 'RULE', { out: 'none' }, 300, 20, { shape: 'rule' }),
  sample('deco', 'HATCH', { out: 'none' }, 300, 40, { shape: 'hatch' }),
  sample('toggle', 'GEAR', joy(4), 150, 74, { feedback: { signal: 'gear', on: ['deployed'], busy: ['deploying', 'retracting'] } }, [
    { name: 'game deployed', signal: 'deployed' },
    { name: 'game moving', signal: 'deploying' },
  ]),
  sample('lamp', 'GEAR', { out: 'none' }, 150, 50, { feedback: { signal: 'gear', on: ['deployed'], busy: ['deploying'] } }, [
    { name: 'no game', signal: null },
    { name: 'off', signal: 'retracted' },
    { name: 'busy', signal: 'deploying' },
    { name: 'on', signal: 'deployed' },
  ]),
  sample('lamp', 'BOOST', { out: 'none' }, 150, 50, { feedback: { signal: 'boost.critical', warn: ['true'] } }, [{ name: 'warn', signal: true }]),
  sample('gauge', 'H2 FUEL', { out: 'none' }, 240, 70, { feedback: { signal: 'fuel', max: 1, unit: '%' } }, [
    { name: 'full', signal: 0.82 },
    { name: 'low', signal: 0.1 },
    { name: 'no game', signal: null },
  ]),
  sample('label', 'SYSTEMS', { out: 'none' }, 260, 30),
]

export function styleguide(app: HTMLElement) {
  const ctx = { send: () => {}, haptic: () => {} }
  const sections = SKINS.map((skin) => {
    const grid = h('div', { class: 'sg-grid' })
    for (const s of SAMPLES) {
      for (const st of s.states) {
        const view = controls[s.def.kind]({ ...s.def, id: `${s.def.id}-${skin}-${st.name}` }, ctx)
        Object.assign(view.el.style, { position: 'relative', width: `${s.w}px`, height: `${s.hgt}px` })
        if (st.value !== undefined) view.set?.(st.value)
        if (st.pressed) view.el.dataset.state = 'pressed'
        if (st.signal !== undefined) view.signal?.(st.signal ?? undefined)
        grid.append(h('figure', { class: 'sg-item' }, view.el, h('figcaption', {}, `${s.def.kind} · ${st.name}`)))
      }
    }
    return h('section', { class: 'vfd-bezel sg-skin', 'data-skin': skin || undefined },
      h('div', { class: 'vfd-screen sg-screen' },
        h('header', { class: 'vfd-head' }, h('span', { class: 'vfd-title' }, 'STYLEGUIDE'), h('span', { class: 'vfd-sub' }, `// SKIN ${(skin || 'default').toUpperCase()}`)),
        grid))
  })
  document.body.classList.add('sg')
  app.replaceChildren(...sections)
}
