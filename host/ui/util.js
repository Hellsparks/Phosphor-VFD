// Shared helpers for the host window. Talks to Rust through Tauri commands only.
export const { invoke } = window.__TAURI__.core

export const $ = (id) => document.getElementById(id)

export function el(tag, attrs = {}, ...children) {
  const e = document.createElement(tag)
  for (const [k, v] of Object.entries(attrs)) {
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v)
    else if (v === true) e.setAttribute(k, '')
    else if (v !== false && v != null) e.setAttribute(k, v)
  }
  for (const c of children) if (c != null) e.append(c)
  return e
}

export function button(text, fn, cls = 'key') {
  return el('button', { class: cls, onclick: fn }, text)
}

export function section(title, n, ...children) {
  return el('div', { class: 'box' }, el('div', { class: 'hd' }, title, el('b', {}, n)), ...children)
}

/** Show a short message in the footer. */
export function toast(msg, warn = false) {
  const t = $('toast')
  t.textContent = msg
  t.dataset.warn = warn ? '1' : ''
  clearTimeout(toast.timer)
  toast.timer = setTimeout(() => (t.textContent = ''), 5000)
}
