// Host window. Talks to the Rust side through Tauri commands only.
const { invoke } = window.__TAURI__.core

const $ = (id) => document.getElementById(id)

function el(tag, attrs = {}, ...children) {
  const e = document.createElement(tag)
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v)
  for (const c of children) e.append(c)
  return e
}

async function qr(url) {
  const box = el('div', { class: 'qr' })
  // The SVG comes from our own Rust qrcode renderer, never from the network.
  box.innerHTML = await invoke('qr_svg', { text: url })
  return box
}

function button(text, fn, cls = 'key') {
  const b = el('button', { class: cls }, text)
  b.addEventListener('click', fn)
  return b
}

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
  $('status').replaceChildren(...rows.flatMap(([k, v]) => [el('dt', {}, k), el('dd', {}, v)]))
  const warn = $('output-warn')
  if (s.output.startsWith('log')) {
    warn.hidden = false
    warn.textContent =
      'Dry run: nothing reaches the game. On Linux install packaging/linux/70-phosphor-vfd.rules and log in again. On Windows install vJoy 2.2.x.'
  } else if (!s.joystick) {
    warn.hidden = false
    warn.textContent = 'Joystick output unavailable: install vJoy 2.2.x. Keystroke outputs still work.'
  } else {
    warn.hidden = true
  }
}

async function renderLinks() {
  const l = await invoke('links')
  const ts = $('ts')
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
  const lan = $('lan')
  lan.replaceChildren()
  if (l.lan) lan.append(await qr(l.lan), el('span', { class: 'url' }, l.lan))
  else lan.append(el('p', { class: 'dim' }, 'No network address found.'))
}

async function refresh() {
  await Promise.allSettled([renderStatus(), renderLinks()])
}

$('refresh').addEventListener('click', refresh)
$('open-local').addEventListener('click', async () => {
  await invoke('open_url', { url: await invoke('local_url') })
})

refresh()
setInterval(renderStatus, 2000)
