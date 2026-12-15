# apps/ubuntu — App native Ubuntu

Interface native principale (dashboard + Kanban) sur poste Ubuntu.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- **Hors du workspace pnpm** : cette app utilise son propre build system natif.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Token stocké dans un fichier protégé (`chmod 600`) ou dans un stockage chiffré ([tokens](../../docs/security/tokens.md)).

## À définir

Langage / toolkit UI, build system, génération du client API, packaging et distribution.
