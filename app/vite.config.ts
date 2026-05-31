import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { VitePWA } from 'vite-plugin-pwa'

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['favicon.svg', 'icons/*.png'],
      manifest: {
        name: 'Phosphor VFD',
        short_name: 'Phosphor',
        description: 'Star Citizen touch panel controller',
        theme_color: '#0d0e14',
        background_color: '#0d0e14',
        display: 'standalone',
        orientation: 'any',
        start_url: '/',
        icons: [
          { src: 'icons/pwa-192.png',          sizes: '192x192', type: 'image/png' },
          { src: 'icons/pwa-512.png',           sizes: '512x512', type: 'image/png' },
          { src: 'icons/pwa-512-maskable.png',  sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
      workbox: {
        navigateFallback: 'index.html',
        globPatterns: ['**/*.{js,css,html,png,svg,woff2}'],
        // Never cache API calls — they must always go to the live server
        runtimeCaching: [{ urlPattern: /^\/api\//, handler: 'NetworkOnly' }],
      },
      devOptions: { enabled: false },
    }),
  ],
  server: {
    host: true,   // expose on LAN so phone can hit the Vite dev server too
    proxy: {
      '/api': 'http://localhost:8443',
    },
  },
})
