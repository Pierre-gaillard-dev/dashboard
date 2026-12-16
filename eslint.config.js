// @ts-check
import eslint from '@eslint/js';
import tseslint from 'typescript-eslint';

export default tseslint.config(
  { ignores: ['**/dist/**', '**/node_modules/**', 'apps/api/drizzle/**'] },
  eslint.configs.recommended,
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    rules: {
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/consistent-type-imports': 'error',
      '@typescript-eslint/restrict-template-expressions': ['error', { allowNumber: true }],
    },
  },
  {
    // Séparation des couches de l'API : features/ ne touche jamais directement la base ni le disque.
    files: ['apps/api/src/features/**/*.ts'],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            { group: ['drizzle-orm', 'drizzle-orm/*', 'postgres'], message: 'Passer par data/database/.' },
            {
              group: [
                '**/data/database/client*',
                '**/data/database/schema*',
                '**/data/database/helpers*',
                '**/data/database/*/*.tables*',
                '**/data/database/*/*.helpers*',
              ],
              message: 'Passer par <domaine>.queries / <domaine>.mutations (types : <domaine>.types).',
            },
            { group: ['node:fs', 'node:fs/*', 'fs'], message: 'Passer par data/files/.' },
          ],
        },
      ],
    },
  },
  {
    // Tests : `request<T>()` type la réponse attendue.
    files: ['**/test/**/*.ts'],
    rules: { '@typescript-eslint/no-unnecessary-type-parameters': 'off' },
  },
  {
    files: ['**/*.js', '**/*.config.ts'],
    ...tseslint.configs.disableTypeChecked,
  },
);
