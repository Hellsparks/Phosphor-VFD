// LINK page: status, pairing QR codes, Tailscale HTTPS.
import { invoke, $, el, button, section } from './util.js'

const VJOY_URL = 'https://github.com/BrunnerInnovation/vJoy/releases'

async function qr(url) {
  const box = el('div', { class: 'qr' })
  // The SVG comes from our own Rust qrcode renderer, never from the network.
  box.innerHTML = await invoke('qr_svg', { text: url })
  return box
}

export function mount(root) {
  const status = el('dl')
  const warn = el('p', { class: 'warn', hidden: true })
  const ts = el('div', { class: 'link' }, el('p', { class: 'dim' }, 'Looking for Tailscale ...'))
  const lan = el('div', { class: 'link' })
  root.append(
    el('section', { class: 'grid' },
      section('STATUS', '01', status, warn),
      section('TAILSCALE HTTPS', '02', ts),
      section('LOCAL NETWORK', '03', lan,
        el('p', { class: 'dim' }, 'Plain HTTP: works for pressing buttons, but phones cannot install the panel or keep the screen awake.')),
    ),
  )

  async function renderStatus() {
    const s = await invoke('status')
    $('clients').textContent = `${s.clients} PANEL${s.clients === 1 ? '' : 'S'}`
    const rows = [
      ['HOST', s.host],
      ['PORT', String(s.port)],
      ['MODULE', s.module],
      ['OUTPUT', s.output],
      ['JOYSTICK', s.joystick ?? 'not available'],
      ['BUTTONS', String(s.buttons)],
      ['KEYBOARD', s.keyboard ?? 'not available'],
    ]
    status.replaceChildren(...rows.flatMap(([k, v]) => [el('dt', {}, k), el('dd', {}, v)]))
    const os = await invoke('platform')
    if (s.output.startsWith('log')) {
      warn.hidden = false
      warn.replaceChildren(os === 'windows'
        ? 'Dry run: nothing reaches the game.'
        : 'Dry run: nothing reaches the game. Install packaging/linux/70-phosphor-vfd.rules and log in again.')
    } else if (!s.joystick) {
      warn.hidden = false
      warn.replaceChildren('Joystick output unavailable. Keystroke outputs still work.')
      if (os === 'windows') {
        warn.append(' Install the vJoy 2.2.2.0 driver, then restart Phosphor VFD.',
          button('GET VJOY', () => invoke('open_url', { url: VJOY_URL })))
      }
    } else {
      warn.hidden = true
    }
  }

  async function renderLinks() {
    const l = await invoke('links')
    if (l.tailscale_https) {
      ts.replaceChildren(
        await qr(l.tailscale_https),
        el('span', { class: 'url' }, l.tailscale_https),
        button('ENABLE HTTPS', async () => {
          try {
            const out = await invoke('enable_tailscale_https')
            ts.append(el('p', { class: 'dim' }, out.trim() || 'Serving over HTTPS.'))
          } catch (e) {
            ts.append(el('p', { class: 'warn' }, String(e)))
          }
        }, 'key cta'),
        el('p', { class: 'dim' }, `Runs "${l.serve_command}" once. Phones on your tailnet then get a real certificate.`),
      )
    } else {
      ts.replaceChildren(el('p', { class: 'dim' }, 'Tailscale not found or not logged in. Use the local network link, or install Tailscale for HTTPS.'))
    }
    lan.replaceChildren()
    if (l.lan) lan.append(await qr(l.lan), el('span', { class: 'url' }, l.lan))
    else lan.append(el('p', { class: 'dim' }, 'No network address found.'))
  }

  const refresh = () => Promise.allSettled([renderStatus(), renderLinks()])
  refresh()
  setInterval(() => renderStatus().catch(() => {}), 2000)
  return { refresh }
}
