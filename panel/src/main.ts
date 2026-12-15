import '@fontsource/saira-condensed/400.css'
import '@fontsource/saira-condensed/600.css'
import '@fontsource/saira-condensed/700.css'
import '@fontsource/share-tech-mono/400.css'
import './styles/index.css'

import { h } from './dom'
import { Link } from './net'
import { Panel } from './panel'

const KEY_STORE = 'vfd.key'
const DEVICE_STORE = 'vfd.device'

/** The key comes from the pairing link (?k=...) once, then lives in localStorage. */
function accessKey(): string | null {
  const url = new URL(location.href)
  const k = url.searchParams.get('k')
  if (k) {
    localStorage.setItem(KEY_STORE, k)
    url.searchParams.delete('k')
    history.replaceState(null, '', url.pathname + url.search + url.hash)
    return k
  }
  return localStorage.getItem(KEY_STORE)
}

function deviceName(): string {
  let d = localStorage.getItem(DEVICE_STORE)
  if (!d) {
    const kind = /iPad|Tablet|Android(?!.*Mobile)/i.test(navigator.userAgent) ? 'tablet' : /Mobi/i.test(navigator.userAgent) ? 'phone' : 'browser'
    d = `${kind}-${Math.random().toString(36).slice(2, 6)}`
    localStorage.setItem(DEVICE_STORE, d)
  }
  return d
}

/** Shown when there is no key: paste the link or key from the host. */
function pairScreen(app: HTMLElement, reason?: string) {
  const input = h('input', { class: 'vfd-input', placeholder: 'paste link or key', autocomplete: 'off', spellcheck: 'false' })
  const go = h('button', { class: 'vfd-ctl', 'data-kind': 'button', 'data-state': 'cta', type: 'submit' }, h('span', { class: 'vfd-lbl' }, 'LINK'))
  const form = h(
    'form',
    { class: 'vfd-pair' },
    h('span', { class: 'vfd-sub' }, 'PHOSPHOR VFD // SETUP'),
    h('h1', {}, 'LINK TO HOST'),
    h('p', {}, reason ?? 'OPEN THE LINK SHOWN BY THE HOST APP, OR PASTE IT HERE.'),
    input,
    go,
  )
  form.addEventListener('submit', (e) => {
    e.preventDefault()
    const v = input.value.trim()
    const k = v.includes('k=') ? new URL(v, location.href).searchParams.get('k') : v
    if (k) {
      localStorage.setItem(KEY_STORE, k)
      location.reload()
    }
  })
  app.replaceChildren(h('div', { class: 'vfd-bezel' }, h('div', { class: 'vfd-screen' }, form)))
}

async function keepAwake() {
  try {
    await navigator.wakeLock?.request('screen')
  } catch {
    // needs HTTPS and a visible page; not fatal
  }
}

function boot() {
  const app = document.getElementById('app')!
  const key = accessKey()
  if (!key) return pairScreen(app)

  let panel: Panel | undefined = undefined
  const link = new Link(
    key,
    deviceName(),
    (m) => panel?.onMessage(m),
    (s) => {
      if (s === 'denied') {
        localStorage.removeItem(KEY_STORE)
        pairScreen(app, 'THE HOST REJECTED THE SAVED KEY. OPEN A NEW LINK FROM THE HOST APP.')
        return
      }
      panel?.onLink(s)
    },
  )
  panel = new Panel(link)
  app.replaceChildren(panel.root)
  link.connect()

  document.addEventListener('pointerdown', () => void keepAwake(), { once: true })
  document.addEventListener('visibilitychange', () => document.visibilityState === 'visible' && void keepAwake())
}

boot()
