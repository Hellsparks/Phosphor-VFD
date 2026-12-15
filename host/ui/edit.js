// EDIT page: the layout editor, served by the panel and pre-approved for this window.
import { invoke, el } from './util.js'

export function mount(root) {
  root.classList.add('page-fill')
  const frame = el('iframe', { class: 'editor-frame', title: 'Layout editor' })
  root.append(frame)
  invoke('editor_url').then((url) => (frame.src = url))
  return {}
}
