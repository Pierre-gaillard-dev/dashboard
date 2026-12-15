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
docker compose -f compose.dev.yml up -d
pnpm install
```

## Variables d'environnement

| Fichier | Rôle | Versionné |
| --- | --- | --- |
| `.env.example` | Liste de toutes les variables, sans valeurs sensibles | Oui |
| `.env.dev` | Valeurs de développement | Non |
| `.env.prod` | Valeurs de production | Non |

Toute nouvelle variable doit être ajoutée à `.env.example`. Le rôle de chaque variable est documenté par l'app qui l'utilise (ex. [apps/api/docs/configuration.md](../../apps/api/docs/configuration.md)).

## Contrat d'API

Après toute modification des schémas de `packages/shared`, il faut régénérer `openapi.yaml` (voir [api-contract](../architecture/api-contract.md)).
