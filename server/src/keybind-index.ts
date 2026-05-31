/**
 * Keybind index: merges the bundled SC catalog with the user's exported
 * ActionMaps XML, giving each scAction its actual bound key.
 *
 * XML format (SC export via Options → Keybindings → Export All):
 *   <ActionMaps version="...">
 *     <actionmap name="spaceship_general">
 *       <action name="v_toggle_landing_system">
 *         <rebind input="kb1_n"/>
 *       </action>
 *     </actionmap>
 *   </ActionMaps>
 */

import { XMLParser } from 'fast-xml-parser'
import { SC_CATALOG, lookupAction, type CatalogEntry } from './sc-catalog.js'

// ── SC input token → sidecar key name ──────────────────────────────────────
function parseScInput(token: string): string {
  // e.g. "kb1_n" → "n", "lalt+kb1_l" → "lalt+l", "kb1_lshift" → "lshift"
  const parts = token.split('+')
  return parts
    .map((p) => {
      p = p.replace(/^kb\d+_/, '')
      // Normalise SC modifier names → sidecar names
      const map: Record<string, string> = {
        lalt: 'lalt', ralt: 'ralt',
        lshift: 'lshift', rshift: 'rshift', lshft: 'lshift',
        lctrl: 'lctrl', rctrl: 'rctrl',
        f1: 'f1', f2: 'f2', f3: 'f3', f4: 'f4',
        f5: 'f5', f6: 'f6', f7: 'f7', f8: 'f8',
        f9: 'f9', f10: 'f10', f11: 'f11', f12: 'f12',
        space: 'space', enter: 'enter', tab: 'tab',
        backspace: 'backspace', escape: 'esc', delete: 'delete',
        home: 'home', end: 'end',
        np_0: 'num0', np_1: 'num1',
      }
      return map[p.toLowerCase()] ?? p.toLowerCase()
    })
    .filter(Boolean)
    .join('+')
}

// ── Index entry ─────────────────────────────────────────────────────────────
export interface IndexEntry extends CatalogEntry {
  boundKey: string   // actual key on this user's setup (may equal defaultKey)
  userBound: boolean // true if overridden by imported XML
}

// ── State ───────────────────────────────────────────────────────────────────
const userBindings = new Map<string, string>()  // scAction → resolved key string

export function importXML(xmlText: string): { imported: number; errors: string[] } {
  const parser = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: '@_' })
  let doc: unknown
  try {
    doc = parser.parse(xmlText)
  } catch (e) {
    return { imported: 0, errors: [`XML parse error: ${e}`] }
  }

  const root = (doc as Record<string, unknown>)['ActionMaps']
  if (!root) return { imported: 0, errors: ['No <ActionMaps> root element'] }

  let imported = 0
  const errors: string[] = []

  const actionmaps = Array.isArray((root as Record<string, unknown>)['actionmap'])
    ? ((root as Record<string, unknown>)['actionmap'] as unknown[])
    : [(root as Record<string, unknown>)['actionmap']]

  for (const am of actionmaps) {
    if (!am) continue
    const amap = am as Record<string, unknown>
    const actions = Array.isArray(amap['action']) ? amap['action'] as unknown[] : [amap['action']]
    for (const a of actions) {
      if (!a) continue
      const action = a as Record<string, unknown>
      const name = action['@_name'] as string
      if (!name) continue
      const rebinds = Array.isArray(action['rebind']) ? action['rebind'] as unknown[] : [action['rebind']]
      const first = rebinds[0]
      if (!first) continue
      const input = (first as Record<string, unknown>)['@_input'] as string | undefined
      if (!input || input.startsWith('js') || input.startsWith('xi')) continue  // skip joystick/gamepad
      const key = parseScInput(input)
      if (key) {
        userBindings.set(name, key)
        imported++
      } else {
        errors.push(`Could not parse input "${input}" for action "${name}"`)
      }
    }
  }

  return { imported, errors }
}

export function resolveKey(scAction: string): string | null {
  // User's actual binding takes priority
  if (userBindings.has(scAction)) return userBindings.get(scAction)!
  // Fall back to catalog default
  const entry = lookupAction(scAction)
  return entry?.defaultKey || null
}

export function getIndex(): IndexEntry[] {
  return SC_CATALOG.map((e) => ({
    ...e,
    boundKey: userBindings.get(e.scAction) ?? e.defaultKey,
    userBound: userBindings.has(e.scAction),
  }))
}

export function searchIndex(query: string, category?: string): IndexEntry[] {
  const q = query.toLowerCase()
  return getIndex().filter((e) => {
    if (category && e.category !== category) return false
    return (
      e.label.toLowerCase().includes(q) ||
      e.scAction.toLowerCase().includes(q) ||
      e.category.toLowerCase().includes(q) ||
      e.boundKey.includes(q)
    )
  })
}
