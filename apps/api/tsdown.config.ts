import { defineConfig } from 'tsdown';

export default defineConfig({
  entry: ['src/index.ts'],
  format: 'esm',
  platform: 'node',
  target: 'node26',
  outDir: 'dist',
  clean: true,
  // @dashboard/shared est inclus dans le bundle ; les dépendances npm restent externes.
  deps: { alwaysBundle: ['@dashboard/shared'] },
});
