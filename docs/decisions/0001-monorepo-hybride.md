# 0001 — Monorepo hybride

- Statut : Accepté

## Contexte

Le projet mélange des modules JS/TS (API, web) et des apps natives (Kotlin/Android, Ubuntu) qui ont chacune leur outil de build.

## Décision

Toutes les apps sont regroupées dans un seul dépôt, sous `apps/` (option C). pnpm ne gère que les modules JS/TS (`apps/api`, `apps/web`, `apps/diagram`, `packages/*`). Les apps natives gardent leurs outils (Gradle, etc.).

## Conséquences

- Une vue unique sur tout le projet, avec une doc centralisée.
- Pas de partage de code entre le TS et les apps natives : il faut un contrat ([0003](0003-contrat-openapi.md)).
- Chaque nouvelle app JS/TS doit être ajoutée à `pnpm-workspace.yaml`.
