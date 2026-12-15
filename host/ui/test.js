// TEST page: fire any output by hand, with an optional delay so you can
// switch to the game's bind menu first. The monitor shows what is held now.
import { invoke, el, button, section, toast } from './util.js'

const AXES = ['x', 'y', 'z', 'rx', 'ry', 'rz', 'slider', 'dial']
const DIRS = ['up', 'right', 'down', 'left']

export function mount(root) {
  let delay = 0
  const fire = (output, value) =>
    invoke('test_output', { cmd: { output, delay_ms: delay, value: value ?? null } })
      .then(() => delay && toast(`Firing in ${delay / 1000} s. Switch to the game now.`))
      .catch((e) => toast(String(e), true))

  // Delay selector: the bind helper.
  const delays = [0, 3000, 5000]
  const delayKeys = delays.map((d) =>
    button(d ? `${d / 1000} S` : 'NOW', () => {
      delay = d
      delayKeys.forEach((b, i) => (b.dataset.on = delays[i] === d ? '1' : ''))
    }, 'key seg'))
  delayKeys[0].dataset.on = '1'

  const btnGrid = el('div', { class: 'btn-grid' })
  const btnCells = []
  for (let n = 1; n <= 56; n++) {
    const b = el('button', { class: 'cell', title: `Joystick button ${n}` }, String(n).padStart(2, '0'))
    b.addEventListener('click', () => fire({ out: 'joy_button', device: 1, button: n }))
    btnCells[n] = b
    btnGrid.append(b)
  }

  const axisRows = AXES.map((a) => {
    const range = el('input', { type: 'range', min: 0, max: 1000, value: 500 })
    const val = el('span', { class: 'num' }, '--')
    range.addEventListener('input', () => {
      const v = range.value / 1000
      invoke('test_output', { cmd: { output: { out: 'axis', device: 1, axis: a }, delay_ms: 0, value: v } })
    })
    const row = el('div', { class: 'axis-row' },
      el('span', { class: 'lbl' }, a.toUpperCase()),
      range,
      val,
      button('SWEEP', () => fire({ out: 'axis', device: 1, axis: a }), 'key sm'))
    return { a, row, range, val }
  })

  const hatRows = [1, 2].map((hat) =>
    el('div', { class: 'hat-row' }, el('span', { class: 'lbl' }, `HAT ${hat}`),
      ...DIRS.map((dir) => {
        const b = button(dir.toUpperCase(), () => fire({ out: 'hat', device: 1, hat, dir }), 'key sm')
        b.dataset.hat = `${hat}:${dir}`
        return b
      })))

  const keyInput = el('input', { class: 'txt', list: 'key-names', placeholder: 'lalt+d', spellcheck: 'false' })
  const keyList = el('datalist', { id: 'key-names' })
  invoke('key_names').then((names) => keyList.append(...names.map((n) => el('option', { value: n }))))
  const sendKeys = () => {
    const keys = keyInput.value.split('+').map((k) => k.trim().toLowerCase()).filter(Boolean)
    if (keys.length) fire({ out: 'keys', keys })
  }
  keyInput.addEventListener('keydown', (e) => e.key === 'Enter' && sendKeys())

  const heldKeys = el('span', { class: 'num' }, '--')

  root.append(
    el('section', { class: 'test' },
      el('div', { class: 'row' },
        el('span', { class: 'hd-inline' }, 'FIRE'),
        ...delayKeys,
        el('span', { class: 'dim' }, 'Pick 3 S, press a control, then click into the game\'s bind field.')),
      section('JOYSTICK BUTTONS', '01', btnGrid),
      el('div', { class: 'grid' },
        section('AXES', '02', ...axisRows.map((r) => r.row)),
        section('HATS + KEYS', '03', ...hatRows,
          el('div', { class: 'hat-row' }, el('span', { class: 'lbl' }, 'KEYS'), keyInput, keyList,
            button('SEND', sendKeys, 'key sm')),
          el('div', { class: 'hat-row' }, el('span', { class: 'lbl' }, 'HELD'), heldKeys))),
    ),
  )

  async function poll() {
    if (root.hidden) return
    let m
    try {
      m = await invoke('monitor')
    } catch {
      return
    }
    const held = new Set(m.buttons.filter(([d]) => d === 1).map(([, b]) => b))
    for (let n = 1; n <= 56; n++) btnCells[n].dataset.on = held.has(n) ? '1' : ''
    const ax = new Map(m.axes.filter(([d]) => d === 1).map(([, a, v]) => [a, v]))
    for (const r of axisRows) {
      const v = ax.get(r.a)
      r.val.textContent = v == null ? '--' : String(Math.round(v * 100)).padStart(3, ' ') + '%'
      if (v != null && document.activeElement !== r.range) r.range.value = Math.round(v * 1000)
    }
    const hats = new Set(m.hats.map(([, h, d]) => `${h}:${d}`))
    root.querySelectorAll('[data-hat]').forEach((b) => (b.dataset.on = hats.has(b.dataset.hat) ? '1' : ''))
    heldKeys.textContent = m.keys.length ? m.keys.join(' + ').toUpperCase() : '--'
  }
  setInterval(poll, 150)
  return { refresh: poll }
}
