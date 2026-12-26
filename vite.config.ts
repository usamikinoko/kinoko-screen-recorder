import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { resolve } from 'node:path'

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    target: 'chrome110',
    rollupOptions: {
      input: {
        main: resolve(import.meta.dirname, 'index.html'),
        bubble: resolve(import.meta.dirname, 'bubble.html'),
        region: resolve(import.meta.dirname, 'region.html'),
      },
    },
  },
})
