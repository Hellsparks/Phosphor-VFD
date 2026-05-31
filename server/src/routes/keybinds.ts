import { Router } from 'express'
import multer from 'multer'
import { importXML, searchIndex, getIndex } from '../keybind-index.js'
import { catalogCategories } from '../sc-catalog.js'

const router = Router()
const upload = multer({ storage: multer.memoryStorage(), limits: { fileSize: 2 * 1024 * 1024 } })

// GET /api/keybinds?q=landing&category=Flight
router.get('/keybinds', (req, res) => {
  const q = (req.query.q as string) ?? ''
  const cat = req.query.category as string | undefined
  res.json(q || cat ? searchIndex(q, cat) : getIndex())
})

// GET /api/keybinds/categories
router.get('/keybinds/categories', (_req, res) => {
  res.json(catalogCategories())
})

// POST /api/keybinds/import  (multipart: field name "xml")
router.post('/keybinds/import', upload.single('xml'), (req, res) => {
  if (!req.file) { res.status(400).json({ error: 'No file uploaded' }); return }
  const text = req.file.buffer.toString('utf8')
  const result = importXML(text)
  res.json(result)
})

export default router
