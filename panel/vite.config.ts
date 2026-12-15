import { defineConfig } from 'vite'

// `npm run dev` serves the panel with hot reload and forwards the WebSocket
// to a running host (`cargo run -p vfd-server -- --dry-run`).
export default defineConfig({
  build: { target: 'es2022', assetsInlineLimit: 0 },
  server: {
    host: true,
    proxy: { '/ws': { target: 'ws://localhost:7766', ws: true }, '/api': 'http://localhost:7766' },
  },
})
