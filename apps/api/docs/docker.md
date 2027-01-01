# Image Docker

> Vue d'ensemble du déploiement : [docs/deployment/](../../../docs/deployment/README.md).

`apps/api/Dockerfile`, construit **depuis la racine** du dépôt (`docker build -f apps/api/Dockerfile .`, ou via `compose.yml`) :

1. **build** : Node 26 slim + pnpm 12 (installé par npm : Node 26 ne fournit plus corepack), `pnpm install --frozen-lockfile` limité à l'API et ses dépendances, `tsdown`, puis `pnpm deploy --prod` pour n'embarquer que les dépendances de production.
2. **runtime** : Node 26 slim, utilisateur `node` (non-root), avec `dist/`, `drizzle/` et `node_modules` de production.

- Au démarrage, les **migrations** sont appliquées avant l'ouverture du port.
- `HEALTHCHECK` sur `GET /health`.
- `.dockerignore` à la racine exclut `node_modules`, `dist`, `.env*` (sauf `.env.example`), `.git`, `docs` et les apps natives.

## Pièces jointes

Les fichiers joints aux tickets sont écrits dans `/data/attachments` (`ATTACHMENTS_DIR`, fixé dans l'image). Le dossier appartient à l'utilisateur `node`. `compose.yml` y monte le volume `attachments-data` : sans volume, les fichiers disparaissent avec le conteneur.
