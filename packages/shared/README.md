# packages/shared — Contrat d'API et code partagé

> Doc transverse : [contrat d'API](../../docs/architecture/api-contract.md), [monorepo](../../docs/architecture/monorepo.md).

C'est la **source de vérité du contrat d'API**.

## Contenu

```
packages/shared/
├── src/
│   ├── schemas/        # Schémas Zod par domaine (project, ticket, diagram…)
│   ├── routes/         # Contrats de routes (@hono/zod-openapi) : méthode, chemin, entrées, sorties
│   └── index.ts
├── scripts/            # Génération de openapi.yaml
└── openapi.yaml        # GÉNÉRÉ, commité, ne jamais modifier à la main
```

## Règles

- `openapi.yaml` est **généré** depuis les schémas Zod. Toute modification passe par `src/`, puis on relance la génération.
- Les schémas sont des **DTO d'API**, indépendants des tables Drizzle (voir [api-contract](../../docs/architecture/api-contract.md#contrat-dapi-et-modèle-de-données-sont-séparés)).
- Pas de logique métier propre à une app.
- Pas de dépendance vers une app (`apps/*`).
- Dépendances limitées : `zod`, `@hono/zod-openapi`.

## Consommation

- Apps TS (`apps/api`, `apps/web`, `apps/diagram`) : dépendance de workspace (ex. `"@dashboard/shared": "workspace:*"`), consommée depuis les sources TS. `tsdown` l'inclut au build de l'API.
- Apps natives : seulement `openapi.yaml`.

## À définir

Le nom exact du package et les commandes (`generate`, `check`).
