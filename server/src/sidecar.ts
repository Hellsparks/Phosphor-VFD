/**
 * Persistent input sidecar manager.
 *
 * Spawns keypress.py once at startup. Each send() writes one JSON line to the
 * process stdin and resolves when the matching response line arrives on stdout.
 * On crash the process auto-restarts and any in-flight commands are rejected.
 */

import { spawn, ChildProcess } from 'node:child_process'
import * as readline from 'node:readline'
import { fileURLToPath } from 'node:url'
import { dirname, resolve } from 'node:path'
import { existsSync } from 'node:fs'

const __dirname = dirname(fileURLToPath(import.meta.url))

export interface SidecarResult {
  ok: boolean
  error?: string
}

type Resolver = (r: SidecarResult) => void

// Locate the Python interpreter and keypress.py
function findPython(): string {
  const candidates = ['python3', 'python']
  // On Windows, prefer 'python'
  if (process.platform === 'win32') candidates.reverse()
  return candidates[0]
}

function findScript(): string {
  // dev: server/src/ → ../../input/keypress.py
  // packaged: relative to sidecar binary (Tauri will set SIDECAR_DIR)
  const dev = resolve(__dirname, '../../input/keypress.py')
  if (existsSync(dev)) return dev
  throw new Error(`keypress.py not found (looked at ${dev})`)
}

// Use project venv if present (dev), else fall back to system python
function findInterpreter(): string {
  const venv = resolve(__dirname, '../../input/.venv/bin/python3')
  if (existsSync(venv)) return venv
  return findPython()
}

let proc: ChildProcess | null = null
let rl: readline.Interface | null = null
const pending: Resolver[] = []
let restarting = false

function rejectAll(reason: string) {
  while (pending.length) {
    pending.shift()!({ ok: false, error: reason })
  }
}

function start() {
  if (restarting) return
  restarting = true

  const interpreter = findInterpreter()
  const script = findScript()

  proc = spawn(interpreter, [script], {
    stdio: ['pipe', 'pipe', 'inherit'],
  })

  rl = readline.createInterface({ input: proc.stdout! })

  rl.on('line', (line) => {
    const resolver = pending.shift()
    if (!resolver) return
    try {
      resolver(JSON.parse(line) as SidecarResult)
    } catch {
      resolver({ ok: false, error: `bad response: ${line}` })
    }
  })

  proc.on('spawn', () => {
    restarting = false
    console.log(`[sidecar] started pid=${proc?.pid} (${interpreter})`)
  })

  proc.on('error', (err) => {
    console.error(`[sidecar] error: ${err.message}`)
  })

  proc.on('exit', (code, signal) => {
    proc = null
    rl = null
    restarting = false
    console.warn(`[sidecar] exited code=${code} signal=${signal} — restarting in 1s`)
    rejectAll(`sidecar exited (code=${code})`)
    setTimeout(start, 1000)
  })
}

export function send(cmd: object): Promise<SidecarResult> {
  return new Promise((resolve) => {
    if (!proc || !proc.stdin || proc.stdin.destroyed) {
      resolve({ ok: false, error: 'sidecar not ready' })
      return
    }
    pending.push(resolve)
    proc.stdin.write(JSON.stringify(cmd) + '\n')
  })
}

export function initSidecar() {
  start()
}
