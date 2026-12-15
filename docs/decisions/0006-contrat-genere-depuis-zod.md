# 0006 — Contrat Zod comme source, OpenAPI généré, routes `/v1`

- Statut : Accepté. Précise l'[ADR 0003](0003-contrat-openapi.md).

## Contexte

Maintenir à la main à la fois des schémas Zod et un `openapi.yaml` mène à des divergences. Les apps natives ont besoin d'un fichier OpenAPI et ne peuvent pas exécuter du TypeScript.

## Décision

- Les schémas Zod et les contrats de routes, dans `packages/shared`, sont la **seule source**.
- `packages/shared/openapi.yaml` est **généré** et **commité**. Une vérification bloque s'il n'est pas à jour.
- Les schémas d'API sont des DTO indépendants des tables Drizzle.
- Toutes les routes sont préfixées par **`/v1`**.

## Conséquences

- Un seul endroit à modifier pour faire évoluer l'API.
- Les apps natives génèrent leur client depuis un fichier toujours à jour.
- Un changement cassant implique `/v2` et une période où les deux versions coexistent.
