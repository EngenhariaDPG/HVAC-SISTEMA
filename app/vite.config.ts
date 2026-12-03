import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

// Telas do Eng HVAC: `pnpm build` (ou `build:hvac`) gera `dist-hvac`, que o `EngHVAC.exe` embute
// (`hvac/apps/desktop/tauri.conf.json`, `frontendDist`). Entrada: `hvac.html` → `src/hvac/main.ts`.
export default defineConfig({
  plugins: [svelte(), tailwindcss()],
  // `$lib/...` = o canal com o núcleo Rust e os componentes básicos (modal, avisos)
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  clearScreen: false,
  server: { port: 5173, strictPort: true, open: '/hvac.html' },
  build: { target: 'es2021', outDir: 'dist-hvac', emptyOutDir: true, rollupOptions: { input: 'hvac.html' } },
  test: { environment: 'node' },
});
