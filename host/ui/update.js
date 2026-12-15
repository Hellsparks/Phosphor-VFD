// Update popup: checks the latest GitHub release, offers to install it.
import { el, invoke, button } from './util.js'

const FIRST_CHECK_MS = 10_000
const EVERY_MS = 6 * 60 * 60 * 1000
const SKIP_KEY = 'vfd-skip-update'

let dialog

async function check(manual = false) {
  let u
  try {
    u = await invoke('check_update')
  } catch (e) {
    if (manual) show(el('p', { class: 'warn' }, `Could not check for updates: ${e}`), [button('CLOSE', close)])
    return
  }
  if (!u) {
    if (manual) show(el('p', {}, 'You have the latest version.'), [button('CLOSE', close)])
    return
  }
  if (!manual && localStorage.getItem(SKIP_KEY) === u.version) return
  await invoke('show_window')
  const body = [
    el('p', {}, `Version ${u.version} is out. You have ${u.current}.`),
    u.notes ? el('pre', { class: 'notes' }, u.notes) : null,
  ]
  const later = button('LATER', () => {
    localStorage.setItem(SKIP_KEY, u.version)
    close()
  })
  if (u.can_install) {
    const go = button('UPDATE AND RESTART', async () => {
      go.disabled = true
      go.textContent = 'DOWNLOADING ...'
      try {
        await invoke('install_update')
      } catch (e) {
        go.disabled = false
        go.textContent = 'UPDATE AND RESTART'
        dialog.querySelector('.err')?.remove()
        dialog.querySelector('.body').append(el('p', { class: 'warn err' }, String(e)))
      }
    }, 'key cta')
    show(body, [later, go])
  } else {
    body.push(el('p', { class: 'dim' }, 'This copy came from a package (makepkg or .deb). Update it the same way: run makepkg -si again, or install the new .deb.'))
    show(body, [later, button('OPEN RELEASE PAGE', () => invoke('open_url', { url: u.page }), 'key cta')])
  }
}

function show(body, actions) {
  close()
  dialog = el('div', { class: 'modal', role: 'dialog', 'aria-label': 'Update' },
    el('div', { class: 'box' },
      el('div', { class: 'hd' }, 'UPDATE AVAILABLE', el('b', {}, 'UP')),
      el('div', { class: 'body' }, ...[body].flat()),
      el('div', { class: 'row' }, ...actions)))
  document.body.append(dialog)
}

function close() {
  dialog?.remove()
  dialog = undefined
}

export function start() {
  setTimeout(() => check(), FIRST_CHECK_MS)
  setInterval(() => check(), EVERY_MS)
}

export const checkNow = () => check(true)
