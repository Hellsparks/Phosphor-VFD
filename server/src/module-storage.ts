/**
 * Disk-backed module storage.
 * Modules live in: $XDG_DATA_HOME/phosphor-vfd/modules/<id>/
 *   module.json   — the validated manifest
 *   assets/       — extracted asset files
 *   theme.css     — sanitized CSS (if present)
 */

import { mkdirSync, writeFileSync, readFileSync, readdirSync, existsSync } from 'node:fs'
import { mkdir, writeFile, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import os from 'node:os'
import type { SchelmModule } from './types/schelm.js'

function dataDir(): string {
  const base =
    process.env.XDG_DATA_HOME ??
    (process.platform === 'win32'
      ? process.env.APPDATA ?? join(os.homedir(), 'AppData', 'Roaming')
      : join(os.homedir(), '.local', 'share'))
  return join(base, 'phosphor-vfd', 'modules')
}

export function moduleDir(id: string): string {
  return join(dataDir(), id)
}

export function ensureDataDir(): void {
  mkdirSync(dataDir(), { recursive: true })
}

export async function saveModule(
  mod: SchelmModule,
  assets: Map<string, Uint8Array>,
  sanitizedCSS?: string,
): Promise<void> {
  const dir = moduleDir(mod.id)
  await mkdir(join(dir, 'assets'), { recursive: true })
  await writeFile(join(dir, 'module.json'), JSON.stringify(mod, null, 2))
  if (sanitizedCSS) await writeFile(join(dir, 'theme.css'), sanitizedCSS)
  for (const [name, data] of assets) {
    await writeFile(join(dir, 'assets', name), data)
  }
}

export function loadModule(id: string): SchelmModule | null {
  const path = join(moduleDir(id), 'module.json')
  if (!existsSync(path)) return null
  try {
    return JSON.parse(readFileSync(path, 'utf8')) as SchelmModule
  } catch {
    return null
  }
}

export async function loadAsset(id: string, filename: string): Promise<Buffer | null> {
  const path = join(moduleDir(id), 'assets', filename)
  if (!existsSync(path)) return null
  try {
    return await readFile(path)
  } catch {
    return null
  }
}

export function listSavedIds(): string[] {
  const dir = dataDir()
  if (!existsSync(dir)) return []
  try {
    return readdirSync(dir, { withFileTypes: true })
      .filter((d) => d.isDirectory())
      .map((d) => d.name)
  } catch {
    return []
  }
}
