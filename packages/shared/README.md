# packages/shared — Contrat d'API (`@dashboard/shared`)

> Doc transverse : [contrat d'API](../../docs/architecture/api-contract.md), [monorepo](../../docs/architecture/monorepo.md).

C'est la **source de vérité du contrat d'API**.

## Contenu

```
packages/shared/
├── src/
│   ├── schemas/        # Schémas Zod (DTO) par domaine : common, core, projects, tickets, diagrams
│   ├── routes/         # Contrats de routes (createRoute) : méthode, chemin, entrées, réponses
│   └── index.ts        # Exporte tout + allRoutes + openApiDocument
├── scripts/
│   └── generate-openapi.ts
└── openapi.yaml        # GÉNÉRÉ, commité, ne jamais modifier à la main
```

## Commandes

| Commande (depuis la racine)                      | Rôle                                                                 |
| ------------------------------------------------ | -------------------------------------------------------------------- |
| `pnpm generate`                                  | Régénère `openapi.yaml`                                              |
| `pnpm --filter @dashboard/shared generate:check` | Échoue si `openapi.yaml` n'est pas à jour (inclus dans `pnpm check`) |

## Règles

- `openapi.yaml` est **généré** depuis les schémas Zod. Toute modification passe par `src/`, puis `pnpm generate`.
- Les schémas sont des **DTO d'API** en camelCase, indépendants des tables Drizzle (voir [api-contract](../../docs/architecture/api-contract.md#contrat-dapi-et-modèle-de-données-sont-séparés)).
- Toujours importer `z` depuis `@hono/zod-openapi` (Zod étendu avec `.openapi()`).
- Chaque route déclare un `operationId` unique (`listProjects`, `updateTicket`) : il nomme les méthodes des clients générés. La génération échoue s'il manque ou existe en double.
- Un schéma exposé dans le contrat est nommé avec `.openapi('Nom')` pour apparaître dans `components.schemas`.
- Les listes de valeurs partagées avec la base (`STATUS_CATEGORIES`, `TICKET_PRIORITIES`…) sont exportées ici et réutilisées par le schéma Drizzle.
- Pas de logique métier, pas de dépendance vers une app (`apps/*`).

## Consommation

- Apps TS : dépendance `"@dashboard/shared": "workspace:*"`, consommée depuis les sources TS (`exports` → `src/index.ts`). `tsdown` l'inclut dans le bundle de l'API.
- Apps natives : seulement `openapi.yaml`.
