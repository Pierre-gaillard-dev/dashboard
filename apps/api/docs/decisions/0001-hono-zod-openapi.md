# 0001 — Hono + `@hono/zod-openapi` pour l'API

- Statut : Accepté

## Contexte

L'API doit respecter un contrat OpenAPI consommé par des clients natifs, avec des schémas Zod partagés. Les options étudiées : Hono, Fastify (+ type provider Zod + swagger), NestJS.

## Décision

**Hono** avec **`@hono/zod-openapi`** : chaque route est déclarée avec ses schémas Zod, ce qui permet de générer l'OpenAPI et de typer les handlers.

## Conséquences

- Le contrat est déclaré avant le code, et typé de bout en bout. Un client typé est possible pour les apps web.
- Le framework est léger et moderne.
- Il y a moins de plugins prêts à l'emploi que chez Fastify : upload multipart, cookies et rate limiting s'intègrent avec les helpers et middlewares Hono.
- Le serveur Node passe par `@hono/node-server`.
