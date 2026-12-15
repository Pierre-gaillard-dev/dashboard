import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    globalSetup: ['./test/global-setup.ts'],
    // Les tests d'intégration partagent une base : pas d'exécution parallèle des fichiers.
    fileParallelism: false,
    testTimeout: 15_000,
  },
});
