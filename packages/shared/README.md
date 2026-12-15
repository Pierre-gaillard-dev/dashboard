# packages/shared — Contrats et code partagé

> Doc transverse : [monorepo](../../docs/architecture/monorepo.md), [contrat d'API](../../docs/architecture/api-contract.md).

## Contenu

- **Contrat OpenAPI** (`openapi.json` / `openapi.yaml`) : source de vérité de l'API pour tous les clients, y compris les apps natives.
- **Schémas Zod** : validation côté API, réutilisables côté web.
- **Types et helpers** TypeScript partagés entre les modules JS/TS (`apps/api`, `apps/web`, `apps/diagram`).

## Règles

- Pas de logique métier propre à une app.
- Pas de dépendance vers une app (`apps/*`).
- Toute évolution du contrat doit rester synchronisée avec les schémas Zod.

## À définir

Le sens de génération Zod ↔ OpenAPI, et l'emplacement du fichier de spec (ici, ou dans un package `packages/contracts` dédié).
