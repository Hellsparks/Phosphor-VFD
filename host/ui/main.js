// Host window: soft keys switch between pages.
import { $, el, invoke } from './util.js'
import * as link from './link.js'
import * as test from './test.js'
import * as modules from './modules.js'
import * as devices from './devices.js'
import * as edit from './edit.js'
import * as update from './update.js'

const pages = { LINK: link, TEST: test, EDIT: edit, MODULES: modules, DEVICES: devices }
const mounted = {}
const keys = $('tabs')

function show(name) {
  for (const [n, root] of Object.entries(mounted)) root.el.hidden = n !== name
  if (!mounted[name]) {
    const root = el('div', { class: 'page' })
    $('pages').append(root)
    mounted[name] = { el: root, api: pages[name].mount(root) }
  }
  mounted[name].el.hidden = false
  mounted[name].api?.refresh?.()
  keys.querySelectorAll('button').forEach((b) => (b.dataset.on = b.textContent === name ? '1' : ''))
}

for (const name of Object.keys(pages)) {
  keys.append(el('button', { class: 'tab', onclick: () => show(name) }, name))
}
show('LINK')

// A device waiting for approval shows a banner on every page.
async function watchPending() {
  try {
    const d = await invoke('devices')
    const banner = $('pending')
    if (!d.pending.length) {
      banner.hidden = true
      return
    }
    const p = d.pending[0]
    banner.replaceChildren(
      el('span', {}, `NEW DEVICE: ${p.name.toUpperCase()} (${p.id.toUpperCase()}) WANTS TO CONNECT`),
      el('span', { class: 'spacer' }),
      el('button', { class: 'key sm cta', onclick: () => invoke('decide_device', { id: p.id, approve: true }).then(watchPending) }, 'APPROVE'),
      el('button', { class: 'key sm', onclick: () => invoke('decide_device', { id: p.id, approve: false }).then(watchPending) }, 'DENY'),
    )
    banner.hidden = false
  } catch {}
}
setInterval(watchPending, 1000)

$('open-local').addEventListener('click', async () => invoke('open_url', { url: await invoke('local_url') }))

update.start()
$('check-update').addEventListener('click', () => update.checkNow())
