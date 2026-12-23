# Contrat d'API (OpenAPI)

## Principe

La communication entre le backend et les clients se fait **strictement** :

- par HTTP/JSON ;
- selon une spécification **OpenAPI**.

**Aucun fichier de code métier** n'est partagé entre le backend et les apps natives (Kotlin, Ubuntu). Le contrat OpenAPI est la seule interface ([ADR 0003](../decisions/0003-contrat-openapi.md)).

## Zod est la source, OpenAPI est généré

On n'écrit **jamais** `openapi.yaml` à la main ([ADR 0006](../decisions/0006-contrat-genere-depuis-zod.md)).

```
packages/shared/src/schemas/*   ─┐
packages/shared/src/routes/*    ─┴─► script de génération ─► packages/shared/openapi.yaml (commité)
```

1. Les **schémas Zod** (corps de requête, réponses, paramètres) et les **contrats de routes** (méthode, chemin, entrées, sorties, codes de réponse) sont écrits dans `packages/shared`, avec `@hono/zod-openapi`.
2. `apps/api` implémente ces routes. Le typage garantit que chaque handler respecte son contrat.
3. Un script génère `packages/shared/openapi.yaml`. Ce fichier est **commité** pour que les apps natives puissent l'utiliser sans Node.
4. Une vérification (CI ou pre-commit) échoue si `openapi.yaml` n'est plus à jour par rapport aux schémas.

## Chaque route a un `operationId`

Chaque contrat de route déclare un `operationId` unique, en camelCase : un verbe puis la ressource (`listProjects`, `updateTicket`, `moveProjectBloc`). Les clients générés des apps natives s'en servent pour nommer leurs méthodes. Sans lui, le nom serait dérivé du chemin (`patch_v1_tickets_id`).

Le script de génération échoue si un `operationId` manque ou existe en double. Renommer un `operationId` renomme une méthode dans chaque client généré.

## Contrat d'API et modèle de données sont séparés

Les schémas du contrat (`packages/shared`) sont des **DTO écrits à la main**. Ils ne sont **pas** dérivés des tables Drizzle. Une évolution de la base ne doit pas modifier l'API sans qu'on le décide. Si besoin, `drizzle-zod` ne s'utilise qu'à l'intérieur de `apps/api`.

## Versionnement

- Toutes les routes sont préfixées par **`/v1`**.
- Les apps natives installées ne se mettent pas à jour en même temps que l'API : un changement cassant implique une nouvelle version (`/v2`), avec une période où les deux versions coexistent.

## Rôles

| Acteur                       | Rôle vis-à-vis du contrat                                  |
| ---------------------------- | ---------------------------------------------------------- |
| `packages/shared`            | Définit le contrat (Zod) et contient `openapi.yaml` généré |
| `apps/api`                   | Implémente le contrat                                      |
| `apps/web`, `apps/diagram`   | Importent directement les schémas et types TS              |
| `apps/kotlin`, `apps/ubuntu` | Génèrent leur client depuis `openapi.yaml`                 |
| Portfolio (externe)          | Consomme le sous-ensemble public en lecture seule          |

## Documentation interactive

L'API expose `/docs` (Scalar) et `/openapi.json`, **activés par défaut hors production** (`API_DOCS_ENABLED`).

## À définir

- L'outil de génération du client Kotlin. Celui de l'app Ubuntu est choisi : [décision 0005 de l'app](../../apps/ubuntu/docs/decisions/0005-client-api-openapi-to-rust.md).
