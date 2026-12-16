# Développement de l'API

> Prérequis et mise en place générale : [docs/development/](../../../docs/development/README.md).

## Lancer

```bash
docker compose -f compose.dev.yml --env-file .env.dev up -d   # PostgreSQL 18 (depuis la racine)
pnpm --filter @dashboard/api dev                               # API en watch (tsx), migrations au démarrage
```

- API : http://localhost:3000
- Documentation interactive : http://localhost:3000/docs (contrat brut : `/openapi.json`)

## Commandes (`pnpm --filter @dashboard/api <commande>`)

| Commande              | Rôle                                                         |
| --------------------- | ------------------------------------------------------------ |
| `dev`                 | API en watch, avec `.env.dev`                                |
| `build`               | Bundle `dist/index.mjs` (tsdown, inclut `@dashboard/shared`) |
| `start`               | Lance le bundle                                              |
| `typecheck` / `lint`  | TypeScript / ESLint                                          |
| `test` / `test:watch` | Vitest                                                       |
| `db:generate`         | Génère une migration depuis le schéma Drizzle                |
| `db:migrate`          | Applique les migrations sans démarrer l'API                  |
| `db:dbml`             | Régénère `docs/database/schema.dbml`                         |

## Tests

- **Vitest**, fichiers dans `test/`.
- `test/unit.test.ts` : fonctions pures (règle des dates, slug).
- Les autres fichiers sont des tests d'intégration HTTP (`app.request`) sur une **vraie base** : `<base>_test`, créée automatiquement sur le PostgreSQL du compose de dev, migrée au lancement, vidée avant chaque test. `TEST_DATABASE_URL` permet de pointer ailleurs.
- Le PostgreSQL de dev doit être lancé.

## Faire évoluer l'API

1. **Contrat** : modifier schémas et routes dans `packages/shared`, puis `pnpm generate` à la racine.
2. **Modèle de données** (si besoin) : voir [database.md](database.md).
3. **Accès aux données** : lectures dans `<domaine>.queries.ts`, écritures dans `<domaine>.mutations.ts` (`src/data/database/<domaine>/`, voir [structure.md](structure.md#découpage-des-fichiers)).
4. **Route** : handler dans `src/features/<domaine>/<domaine>.routes.ts` (un nouveau domaine : monter son routeur dans `src/app.ts`).
5. **Tests** dans `test/`, puis `pnpm check` et `pnpm test` à la racine.
