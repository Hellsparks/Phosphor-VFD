import { Router } from 'express'
import multer from 'multer'
import { listModules, getModule, getActiveViewId, setActiveViewId, addModule } from '../store.js'
import { validateSchelm } from '../module-validator.js'
import { saveModule, loadAsset } from '../module-storage.js'

const router = Router()
const upload = multer({ storage: multer.memoryStorage(), limits: { fileSize: 60 * 1024 * 1024 } })

// ── List / fetch ────────────────────────────────────────────────────────────

router.get('/modules', (_req, res) => {
  res.json(listModules())
})

router.get('/modules/:id', (req, res) => {
  const mod = getModule(req.params.id)
  if (!mod) { res.status(404).json({ error: 'not found' }); return }
  res.json(mod)
})

// ── Asset serving ───────────────────────────────────────────────────────────

router.get('/modules/:id/assets/:filename', async (req, res) => {
  const { id, filename } = req.params
  // Block path traversal
  if (filename.includes('..') || filename.includes('/')) {
    res.status(400).json({ error: 'invalid filename' }); return
  }
  const data = await loadAsset(id, filename)
  if (!data) { res.status(404).json({ error: 'asset not found' }); return }
  // Infer content-type
  const ext = filename.split('.').pop()?.toLowerCase()
  const types: Record<string, string> = {
    png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg',
    webp: 'image/webp', woff2: 'font/woff2', ttf: 'font/ttf',
  }
  res.set('Content-Type', types[ext ?? ''] ?? 'application/octet-stream')
  res.set('Cache-Control', 'public, max-age=86400')
  res.send(data)
})

// ── Import ──────────────────────────────────────────────────────────────────

// POST /api/modules/preview — validate only, return manifest for user confirmation
router.post('/modules/preview', upload.single('schelm'), async (req, res) => {
  if (!req.file) { res.status(400).json({ error: 'No file uploaded' }); return }
  const result = await validateSchelm(req.file.buffer)
  if (!result.ok) { res.status(422).json({ error: result.error }); return }
  const m = result.module!
  res.json({
    id: m.id, name: m.name, author: m.author,
    version: m.version, itemCount: m.items.length,
    canvas: m.canvas,
  })
})

// POST /api/modules — validate + save + activate
router.post('/modules', upload.single('schelm'), async (req, res) => {
  if (!req.file) { res.status(400).json({ error: 'No file uploaded' }); return }
  const result = await validateSchelm(req.file.buffer)
  if (!result.ok) { res.status(422).json({ error: result.error }); return }
  const mod = result.module!
  await saveModule(mod, result.assets!, result.sanitizedCSS)
  addModule(mod)
  res.json({ id: mod.id, name: mod.name })
})

// ── Active view ─────────────────────────────────────────────────────────────

router.get('/active-view', (_req, res) => {
  res.json({ id: getActiveViewId() })
})

router.post('/active-view', (req, res) => {
  const { id } = req.body as { id: string }
  if (typeof id !== 'string') { res.status(400).json({ error: 'id required' }); return }
  if (!getModule(id)) { res.status(404).json({ error: 'module not found' }); return }
  setActiveViewId(id)
  res.json({ id })
})

export default router
