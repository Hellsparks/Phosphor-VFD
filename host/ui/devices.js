// DEVICES page: approve new panels, forget old ones.
import { invoke, el, button, section, toast } from './util.js'

function ago(secs) {
  const d = Math.max(0, Date.now() / 1000 - secs)
  if (d < 90) return 'just now'
  if (d < 5400) return `${Math.round(d / 60)} min ago`
  if (d < 172800) return `${Math.round(d / 3600)} h ago`
  return `${Math.round(d / 86400)} days ago`
}

export function mount(root) {
  const pending = el('div', { class: 'dev-list' })
  const approved = el('div', { class: 'dev-list' })
  const require = el('input', { type: 'checkbox' })
  require.addEventListener('change', async () => {
    await invoke('set_require_approval', { on: require.checked })
    toast(require.checked ? 'New devices need your approval.' : 'Approval off: anyone with the link can connect.', !require.checked)
    render()
  })

  root.append(
    el('section', { class: 'grid' },
      section('WAITING', '01', pending),
      section('APPROVED', '02', approved,
        el('label', { class: 'check' }, require, ' Require approval for new devices'),
        el('p', { class: 'dim' }, 'The link key proves a device saw the QR code. Approval makes sure it is one of yours.'))),
  )

  async function render() {
    const d = await invoke('devices')
    require.checked = d.require_approval
    pending.replaceChildren(...(d.pending.length ? d.pending.map((p) =>
      el('div', { class: 'dev', 'data-on': '1' },
        el('span', { class: 'dev-name' }, p.name.toUpperCase()),
        el('span', { class: 'num' }, p.id.toUpperCase()),
        el('span', { class: 'spacer' }),
        button('APPROVE', () => invoke('decide_device', { id: p.id, approve: true }).then(render), 'key sm cta'),
        button('DENY', () => invoke('decide_device', { id: p.id, approve: false }).then(render), 'key sm')))
      : [el('p', { class: 'dim' }, 'No device is waiting. Open the pairing link on a phone or tablet.')]))
    approved.replaceChildren(...(d.approved.length ? d.approved.map((a) =>
      el('div', { class: 'dev', 'data-on': a.online ? '1' : '' },
        el('span', { class: 'dev-name' }, a.name.toUpperCase()),
        el('span', { class: 'num' }, a.id.toUpperCase()),
        el('span', { class: 'dim' }, a.online ? 'online' : ago(a.last_seen)),
        el('span', { class: 'spacer' }),
        button('FORGET', () => invoke('forget_device', { id: a.id }).then(render), 'key sm')))
      : [el('p', { class: 'dim' }, 'None yet.')]))
  }

  render()
  setInterval(() => !root.hidden && render().catch(() => {}), 1500)
  return { refresh: render }
}
