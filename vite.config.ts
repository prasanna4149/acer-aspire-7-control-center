import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
  // Three pages, one for each window.
  build: { target: 'es2022', rollupOptions: { input: ['index.html', 'flyout.html', 'popup.html'] } },
  test: { include: ['src/**/*.test.ts'] },
});
