import { send } from './sidecar.js'
import { resolveKey } from './keybind-index.js'
import type { SchelmBinding, SequenceStep } from './types/schelm.js'

export type ActionPhase = 'start' | 'end' | 'step-up' | 'step-down'

function resolveKeys(binding: SchelmBinding): string[] {
  // Try the keybind index first (user's actual SC bindings from imported XML)
  if (binding.scAction) {
    const key = resolveKey(binding.scAction)
    if (key) return key.includes('+') ? key.split('+') : [key]
  }
  return binding.fallbackKeys ?? []
}

async function execSequence(steps: SequenceStep[]): Promise<void> {
  for (const step of steps) {
    if (step.delay_ms) {
      await new Promise<void>((r) => setTimeout(r, step.delay_ms))
    }
    if (step.keys?.length) {
      await send({ op: 'tap', keys: step.keys })
    }
  }
}

export async function dispatch(
  binding: SchelmBinding,
  phase: ActionPhase,
): Promise<{ ok: boolean; error?: string }> {
  try {
    const keys = resolveKeys(binding)

    // Slider steps
    if (phase === 'step-up') {
      const k = binding.fallbackKeys ?? []
      if (!k.length) return { ok: false, error: 'no fallback keys for slider' }
      return await send({ op: 'tap', keys: k })
    }
    if (phase === 'step-down') {
      // For now, use the same keys — Phase 7 will resolve scActionMin
      const k = binding.fallbackKeys ?? []
      if (!k.length) return { ok: false, error: 'no fallback keys for slider' }
      return await send({ op: 'tap', keys: k })
    }

    const activation = binding.activation

    if (activation === 'tap' && phase === 'start') {
      if (!keys.length) return { ok: false, error: 'no keys' }
      return await send({ op: 'tap', keys })
    }

    if (activation === 'hold') {
      if (!keys.length) return { ok: false, error: 'no keys' }
      if (phase === 'start') return await send({ op: 'down', keys })
      if (phase === 'end')   return await send({ op: 'up',   keys })
    }

    if (activation === 'combo' && phase === 'start') {
      const k = binding.keys ?? keys
      if (!k.length) return { ok: false, error: 'no keys' }
      return await send({ op: 'combo', keys: k })
    }

    if (activation === 'sequence' && phase === 'start') {
      await execSequence(binding.steps ?? [])
      return { ok: true }
    }

    // Ignore end phase for non-hold items
    return { ok: true }
  } catch (err) {
    return { ok: false, error: String(err) }
  }
}
