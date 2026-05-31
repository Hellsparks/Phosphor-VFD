/**
 * .schelm module security validator.
 *
 * Every imported ZIP is treated as untrusted (modules circulate between strangers).
 * Rules:
 *  1. No executable/markup content (.js/.html/.wasm etc.)
 *  2. No SVG in v1 (can embed scripts)
 *  3. No path traversal (.., absolute paths, symlinks)
 *  4. Size / count limits (guard against zip bombs)
 *  5. Schema validation of module.json
 *  6. CSS sanitization via postcss (scoped + stripped of dangerous constructs)
 */

import { unzipSync, type Unzipped } from 'fflate'
import postcss from 'postcss'
import type { SchelmModule } from './types/schelm.js'

// ── Limits ─────────────────────────────────────────────────────────────────
const MAX_UNCOMPRESSED_BYTES = 50 * 1024 * 1024   // 50 MB
const MAX_FILE_COUNT         = 200
const MAX_JSON_BYTES         = 512 * 1024          // 512 KB

// ── Allowed file extensions ────────────────────────────────────────────────
const ALLOWED_ASSET_EXTS = new Set(['.png', '.jpg', '.jpeg', '.webp', '.woff2', '.ttf'])
const ALLOWED_NAMES      = new Set(['module.json', 'theme.css'])

function ext(name: string) {
  const i = name.lastIndexOf('.')
  return i >= 0 ? name.slice(i).toLowerCase() : ''
}

function safeRelPath(entry: string): boolean {
  if (entry.startsWith('/') || entry.startsWith('\\')) return false
  if (entry.includes('..')) return false
  if (/[<>:"|?*\x00-\x1f]/.test(entry)) return false
  return true
}

// ── CSS sanitizer ──────────────────────────────────────────────────────────
async function sanitizeCSS(raw: string, scopeClass: string): Promise<string> {
  const BLOCKED_PROPS = new Set([
    'position', 'z-index', 'expression', '-moz-binding',
  ])

  const result = await postcss([
    {
      postcssPlugin: 'schelm-sanitize',
      Once(root) {
        root.walkAtRules((rule) => {
          if (rule.name === 'import') { rule.remove(); return }
          if (rule.name === 'font-face') {
            rule.walkDecls('src', (d) => {
              // Only allow relative urls (no http/https/data)
              if (/url\s*\(\s*['"]?(?:https?:|data:)/i.test(d.value)) d.remove()
            })
          }
        })
        root.walkDecls((decl) => {
          if (BLOCKED_PROPS.has(decl.prop.toLowerCase())) { decl.remove(); return }
          if (/expression\s*\(/i.test(decl.value)) { decl.remove(); return }
          if (/url\s*\(\s*['"]?(?:https?:|data:)/i.test(decl.value)) { decl.remove(); return }
          if (/behavior\s*:/i.test(decl.prop)) { decl.remove(); return }
        })
        // Scope all selectors under the module root class
        root.walkRules((rule) => {
          rule.selectors = rule.selectors.map((sel) =>
            sel.startsWith(':root') ? sel : `.${scopeClass} ${sel}`
          )
        })
      },
    },
  ]).process(raw, { from: undefined })

  return result.css
}

// ── Public API ──────────────────────────────────────────────────────────────

export interface ValidationResult {
  ok: boolean
  error?: string
  module?: SchelmModule
  sanitizedCSS?: string
  assets?: Map<string, Uint8Array>
}

export async function validateSchelm(zipBuffer: Buffer): Promise<ValidationResult> {
  // 1. Unzip
  let unzipped: Unzipped
  try {
    unzipped = unzipSync(new Uint8Array(zipBuffer))
  } catch {
    return { ok: false, error: 'Invalid ZIP file' }
  }

  // 2. File count / size guard (zip bomb)
  const entries = Object.entries(unzipped)
  if (entries.length > MAX_FILE_COUNT)
    return { ok: false, error: `Too many files (max ${MAX_FILE_COUNT})` }

  let totalBytes = 0
  for (const [, data] of entries) totalBytes += data.byteLength
  if (totalBytes > MAX_UNCOMPRESSED_BYTES)
    return { ok: false, error: `Uncompressed size exceeds ${MAX_UNCOMPRESSED_BYTES / 1024 / 1024} MB` }

  // 3. Path safety + extension whitelist
  for (const [name] of entries) {
    if (!safeRelPath(name))
      return { ok: false, error: `Unsafe path: ${name}` }

    const base = name.includes('/') ? name.slice(name.lastIndexOf('/') + 1) : name
    if (ALLOWED_NAMES.has(name)) continue
    if (name.startsWith('assets/') && ALLOWED_ASSET_EXTS.has(ext(base))) continue
    return { ok: false, error: `Disallowed file: ${name}` }
  }

  // 4. module.json must exist
  if (!unzipped['module.json'])
    return { ok: false, error: 'Missing module.json' }
  if (unzipped['module.json'].byteLength > MAX_JSON_BYTES)
    return { ok: false, error: 'module.json too large' }

  // 5. Schema validation
  let mod: SchelmModule
  try {
    mod = JSON.parse(new TextDecoder().decode(unzipped['module.json'])) as SchelmModule
  } catch {
    return { ok: false, error: 'module.json is not valid JSON' }
  }

  if (mod.format !== 1) return { ok: false, error: 'Unsupported format version' }
  if (!mod.id || typeof mod.id !== 'string') return { ok: false, error: 'Missing id' }
  if (!mod.name || typeof mod.name !== 'string') return { ok: false, error: 'Missing name' }
  if (!mod.canvas?.width || !mod.canvas?.height) return { ok: false, error: 'Invalid canvas' }
  if (!Array.isArray(mod.items)) return { ok: false, error: 'items must be an array' }

  // Validate that asset references in items point inside assets/
  for (const item of mod.items) {
    const refs = [item.src, item.style?.normal, item.style?.pressed, mod.canvas.background].filter(Boolean)
    for (const ref of refs) {
      if (!ref) continue
      if (!ref.startsWith('assets/') || ref.includes('..'))
        return { ok: false, error: `Asset reference outside assets/: ${ref}` }
      if (!unzipped[ref])
        return { ok: false, error: `Referenced asset not found in ZIP: ${ref}` }
    }
  }

  // 6. CSS sanitization
  let sanitizedCSS: string | undefined
  if (unzipped['theme.css']) {
    const raw = new TextDecoder().decode(unzipped['theme.css'])
    const scopeClass = `mod-${mod.id.replace(/[^a-z0-9]/gi, '-')}`
    try {
      sanitizedCSS = await sanitizeCSS(raw, scopeClass)
    } catch {
      return { ok: false, error: 'theme.css failed sanitization' }
    }
  }

  // Collect assets
  const assets = new Map<string, Uint8Array>()
  for (const [name, data] of entries) {
    if (name.startsWith('assets/')) assets.set(name.slice('assets/'.length), data)
  }

  return { ok: true, module: mod, sanitizedCSS, assets }
}
