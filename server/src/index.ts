import express from 'express'
import os from 'node:os'
import { resolve, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
import { existsSync } from 'node:fs'
import healthRouter from './routes/health.js'
import modulesRouter from './routes/modules.js'
import actionRouter from './routes/action.js'
import keybindsRouter from './routes/keybinds.js'
import { initSidecar } from './sidecar.js'
import { ensureDataDir, listSavedIds, loadModule } from './module-storage.js'
import { addModule } from './store.js'

const __dirname = dirname(fileURLToPath(import.meta.url))
const PORT = parseInt(process.env.PORT ?? '8443', 10)

const app = express()

app.use(express.json())

// API routes
app.use('/api', healthRouter)
app.use('/api', modulesRouter)
app.use('/api', actionRouter)
app.use('/api', keybindsRouter)

// Serve the Vite-built frontend.
// In dev the Vite dev server (port 5173) proxies /api to this server, so the
// static block is only active when the built dist folder exists.
const distDir = resolve(__dirname, '../../app/dist')
if (existsSync(distDir)) {
  app.use(express.static(distDir))
  // SPA fallback — all non-API paths return index.html (Express 5 named wildcard)
  app.get('*path', (_req, res) => {
    res.sendFile(resolve(distDir, 'index.html'))
  })
}

function lanAddresses(): string[] {
  return Object.values(os.networkInterfaces())
    .flat()
    .filter((i): i is os.NetworkInterfaceInfo => !!i && i.family === 'IPv4' && !i.internal)
    .map((i) => `http://${i.address}:${PORT}`)
}

// Load any previously-saved modules from disk
ensureDataDir()
for (const id of listSavedIds()) {
  const mod = loadModule(id)
  if (mod) addModule(mod)
}

app.listen(PORT, '0.0.0.0', () => {
  console.log(`Phosphor VFD → http://localhost:${PORT}`)
  const lan = lanAddresses()
  if (lan.length) console.log(`             ${lan[0]}  (phone/tablet)`)
  initSidecar()
})
