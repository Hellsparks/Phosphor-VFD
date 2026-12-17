// MODULES page: library of panels. Import, export, switch, delete.
import { invoke, el, button, section, toast } from './util.js'

export function mount(root) {
  const list = el('div', { class: 'mod-list' })
  const comps = el('div', { class: 'mod-list' })
  const file = el('input', { type: 'file', accept: '.json,.vfdc.json,.schelm,application/json,application/zip', hidden: true })
  file.addEventListener('change', async () => {
    const f = file.files?.[0]
    file.value = ''
    if (!f) return
    try {
      const bytes = Array.from(new Uint8Array(await f.arrayBuffer()))
      const info = await invoke('import_module', { bytes })
      toast(info.kind === 'component' ? `Imported component ${info.name}.` : `Imported ${info.name}.`)
      render()
    } catch (e) {
      toast(`Import failed: ${e}`, true)
    }
  })

  root.append(
    section('MODULE LIBRARY', '01',
      el('div', { class: 'row' },
        button('IMPORT FILE', () => file.click(), 'key cta'),
        el('span', { class: 'dim' }, 'Accepts modules (.json, v1 .schelm) and components (.vfdc.json). Exported modules carry the components they use.'),
        file),
      list),
    section('COMPONENTS', '02',
      el('div', { class: 'row' },
        el('span', { class: 'dim' }, 'Runtime controls used with kind "custom". Panels load them without a reinstall.')),
      comps),
  )

  async function render() {
    const { active, modules } = await invoke('modules')
    list.replaceChildren(...modules.map((m) => card(m, m.id === active)))
    const cs = await invoke('components').catch(() => [])
    comps.replaceChildren(...(cs.length ? cs.map(compCard) : [el('span', { class: 'dim' }, 'None yet. Import a .vfdc.json or ask Claude to make one.')]))
  }

  function compCard(c) {
    let armed = false
    const del = button('DELETE', async () => {
      if (!armed) {
        armed = true
        del.textContent = 'CONFIRM DELETE'
        del.dataset.warn = '1'
        setTimeout(() => { armed = false; del.textContent = 'DELETE'; del.dataset.warn = '' }, 3000)
        return
      }
      try {
        await invoke('delete_component', { name: c.name })
        toast(`Deleted ${c.name}.`)
      } catch (e) {
        toast(String(e), true)
      }
      render()
    }, 'key sm')
    return el('div', { class: 'mod' },
      el('div', { class: 'mod-main' },
        el('span', { class: 'mod-name' }, c.name.toUpperCase()),
        el('span', { class: 'dim' }, [`${(c.bytes / 1024).toFixed(1)} KB`, c.css && 'with stylesheet'].filter(Boolean).join(' · '))),
      el('div', { class: 'mod-actions' },
        button('EXPORT', async () => {
          try {
            toast(`Saved to ${await invoke('export_component', { name: c.name })}`)
          } catch (e) {
            toast(String(e), true)
          }
        }, 'key sm'),
        del))
  }

  function card(m, isActive) {
    let armed = false
    const del = m.builtin ? null : button('DELETE', async () => {
      if (!armed) {
        armed = true
        del.textContent = 'CONFIRM DELETE'
        del.dataset.warn = '1'
        setTimeout(() => { armed = false; del.textContent = 'DELETE'; del.dataset.warn = '' }, 3000)
        return
      }
      try {
        await invoke('delete_module', { id: m.id })
        toast(`Deleted ${m.name}.`)
      } catch (e) {
        toast(String(e), true)
      }
      render()
    }, 'key sm')
    return el('div', { class: 'mod', 'data-on': isActive ? '1' : '' },
      el('div', { class: 'mod-main' },
        el('span', { class: 'mod-name' }, m.name.toUpperCase()),
        el('span', { class: 'dim' },
          [m.author, m.version && `v${m.version}`, `${m.controls} controls`, m.builtin && 'built in'].filter(Boolean).join(' · ')),
        el('span', { class: 'mod-pages' }, ...m.pages.map((p) => el('i', {}, p)))),
      el('div', { class: 'mod-actions' },
        isActive
          ? el('span', { class: 'lamp' }, 'ACTIVE')
          : button('USE', async () => {
              try {
                await invoke('activate_module', { id: m.id })
                toast(`${m.name} is now on every panel.`)
              } catch (e) {
                toast(String(e), true)
              }
              render()
            }, 'key sm'),
        button('EXPORT', async () => {
          try {
            toast(`Saved to ${await invoke('export_module', { id: m.id })}`)
          } catch (e) {
            toast(String(e), true)
          }
        }, 'key sm'),
        del))
  }

  render()
  // modules saved from outside (the MCP, a file copy) show when the window gets focus
  window.addEventListener('focus', render)
  return { refresh: render }
}
