# Développement local

Mise en place commune. Le détail propre à chaque app est dans `apps/<app>/docs/` (ex. [apps/api/docs/development.md](../../apps/api/docs/development.md)).

## Prérequis

- **Node.js 26 LTS**
- **pnpm** (version figée dans `package.json`, champ `packageManager`)
- **Docker** + Docker Compose

## Principe

- `compose.dev.yml` ne lance que **PostgreSQL**.
- Les apps JS tournent **en local** (`pnpm --filter <app> dev`), pour un rechargement à chaud rapide et un débogage simple.

```bash
cp .env.example .env.dev                                       # puis ajuster si besoin
docker compose -f compose.dev.yml --env-file .env.dev up -d    # PostgreSQL 18
pnpm install
```

## Variables d'environnement

| Fichier        | Rôle                                                  | Versionné |
| -------------- | ----------------------------------------------------- | --------- |
| `.env.example` | Liste de toutes les variables, sans valeurs sensibles | Oui       |
| `.env.dev`     | Valeurs de développement                              | Non       |
| `.env.prod`    | Valeurs de production                                 | Non       |

Toute nouvelle variable doit être ajoutée à `.env.example`. Le rôle de chaque variable est documenté par l'app qui l'utilise (ex. [apps/api/docs/configuration.md](../../apps/api/docs/configuration.md)).

## Commandes à la racine

| Commande                       | Rôle                                                                          |
| ------------------------------ | ----------------------------------------------------------------------------- |
| `pnpm check`                   | Formatage, types, lint et contrat OpenAPI à jour (à lancer avant de commiter) |
| `pnpm test`                    | Tests de tous les paquets (PostgreSQL de dev lancé)                           |
| `pnpm typecheck` / `pnpm lint` | Types / ESLint sur tous les paquets                                           |
| `pnpm format`                  | Formate tout le dépôt (Prettier)                                              |
| `pnpm generate`                | Régénère `packages/shared/openapi.yaml`                                       |

## Outillage commun

- `tsconfig.base.json` : config TypeScript stricte, étendue par chaque paquet.
- `eslint.config.js` : ESLint typé strict pour tout le dépôt, avec les règles de couches de l'API.
- `.prettierrc.json` : formatage (fichiers générés exclus dans `.prettierignore`).
- `pnpm-workspace.yaml` : `allowBuilds` liste les scripts d'installation autorisés (aucun pour l'instant : esbuild fonctionne sans).

## Authentification en local

Toutes les routes `/v1` exigent une session. Pour se connecter en local, configurer un client Google : [google-oauth.md](google-oauth.md). La documentation interactive `/docs` reste accessible sans session.

## Contrat d'API

Après toute modification des schémas de `packages/shared`, il faut régénérer `openapi.yaml` (voir [api-contract](../architecture/api-contract.md)).
