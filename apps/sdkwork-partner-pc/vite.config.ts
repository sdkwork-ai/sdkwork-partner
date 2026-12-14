import { resolveViteEnvironment, resolveLucideReactEntry } from '../../../sdkwork-specs/tools/vite-runtime-profile.mjs';
import { resolveBrowserDistOutDir } from '../../../sdkwork-specs/tools/browser-dist-layout.mjs';

import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  // React must resolve to one instance: a second copy makes every hook in it read a null dispatcher.
  resolve: { dedupe: ['react', 'react-dom'] },
  build: {
    outDir: resolveBrowserDistOutDir(resolveViteEnvironment(undefined, process.env)),
    emptyOutDir: true,
  },
  plugins: [react(), tailwindcss()],
  server: {
    port: 5186,
  },
});
