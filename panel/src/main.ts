import '@fontsource/saira-condensed/400.css'
import '@fontsource/saira-condensed/600.css'
import '@fontsource/saira-condensed/700.css'
import '@fontsource/share-tech-mono/400.css'
import './styles/index.css'

import { h } from './dom'
import { Link } from './net'
import { Panel } from './panel'
import { styleguide } from './styleguide'
import { Editor } from './editor/editor'
import './editor/editor.css'

const KEY_STORE = 'vfd.key'
const DEVICE_STORE = 'vfd.device'
const TOKEN_STORE = 'vfd.token'

/** Random id this browser keeps forever; the host approves it once. */
function deviceToken(): string {
  // The host's own editor window brings a token that is trusted for this run.
  const given = new URL(location.href).searchParams.get('t')
  if (given) return given
  let t = localStorage.getItem(TOKEN_STORE)
  if (!t) {
    const b = crypto.getRandomValues(new Uint8Array(16))
    t = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('')
    localStorage.setItem(TOKEN_STORE, t)
  }
  return t
}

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

async function bootDemo(app: HTMLElement) {
  const { demoBar, demoLink } = await import('./demo')
  const q = new URL(location.href).searchParams
  const view = q.get('view') ?? 'panel'
  const skin = q.get('skin') ?? undefined
  document.body.classList.add('demo')
  const host = h('div', { class: 'demo-app' })
  app.replaceChildren(demoBar(view), host)
  if (view === 'styleguide') return styleguide(host)
  if (view === 'editor') {
    let ed: Editor | undefined = undefined
    const link = demoLink((m) => ed?.onMessage(m), (s) => ed?.onLink(s))
    ed = new Editor(link)
    host.replaceChildren(ed.root)
    return link.connect()
  }
  let panel: Panel | undefined = undefined
  const link = demoLink((m) => panel?.onMessage(m), (s) => panel?.onLink(s), skin)
  panel = new Panel(link)
  host.replaceChildren(panel.root)
  link.connect()
}

function boot() {
  const app = document.getElementById('app')!
  if (import.meta.env.VITE_DEMO) return void bootDemo(app)
  const route = location.pathname.replace(/\/$/, '')
  if (route === '/styleguide') return styleguide(app)
  const token = deviceToken()
  const key = accessKey()
  if (!key) return pairScreen(app)
  if (route === '/editor') return editor(app, key, token)

  let panel: Panel | undefined = undefined
  const link = new Link(
    key,
    deviceName(),
    token,
    (m) => panel?.onMessage(m),
    (s) => {
      if (s === 'denied') {
        if (link.reason === 'bad key') {
          localStorage.removeItem(KEY_STORE)
          pairScreen(app, 'THE HOST REJECTED THE SAVED KEY. OPEN A NEW LINK FROM THE HOST APP.')
        } else if (link.reason === 'update panel') {
          pairScreen(app, 'THIS PANEL IS OUT OF DATE. RELOAD THE PAGE.')
        } else {
          pairScreen(app, 'THE HOST DID NOT APPROVE THIS DEVICE. OPEN THE LINK AGAIN TO RETRY.')
        }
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

function editor(app: HTMLElement, key: string, token: string) {
  let ed: Editor | undefined = undefined
  const link = new Link(key, 'editor', token, (m) => ed?.onMessage(m), (s) => {
    if (s === 'denied') return pairScreen(app, 'THE HOST DID NOT ACCEPT THIS EDITOR. OPEN IT FROM THE HOST APP.')
    ed?.onLink(s)
  })
  ed = new Editor(link)
  app.replaceChildren(ed.root)
  link.connect()
}


boot()
