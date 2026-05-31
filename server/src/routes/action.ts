import { Router } from 'express'
import { getModule, getActiveViewId } from '../store.js'
import { dispatch, ActionPhase } from '../action-engine.js'
import { send } from '../sidecar.js'

const router = Router()

router.post('/action', async (req, res) => {
  const { viewId, itemId, phase } = req.body as {
    viewId: string
    itemId: string
    phase: ActionPhase
  }

  const id = viewId ?? getActiveViewId()
  const mod = id ? getModule(id) : undefined
  if (!mod) { res.status(404).json({ error: 'no active module' }); return }

  const item = mod.items.find((i) => i.id === itemId)
  if (!item) { res.status(404).json({ error: `item ${itemId} not found` }); return }
  if (!item.binding) { res.status(400).json({ error: 'item has no binding' }); return }

  const result = await dispatch(item.binding, phase)
  res.json(result)
})

// Dev: forward raw op+keys to sidecar
router.post('/test-key', async (req, res) => {
  const { op, keys } = req.body as { op: string; keys: string[] }
  if (!op || !Array.isArray(keys)) { res.status(400).json({ error: 'op and keys[] required' }); return }
  res.json(await send({ op, keys }))
})

export default router
