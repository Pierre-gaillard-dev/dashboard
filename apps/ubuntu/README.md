# apps/ubuntu — App native Ubuntu

Interface native principale (dashboard + Kanban) sur poste Ubuntu.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- **Hors du workspace pnpm** : cette app utilise son propre build system natif.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Token stocké dans un fichier protégé (`chmod 600`) ou dans un stockage chiffré ([tokens](../../docs/security/tokens.md)).

## Documentation

| Page                                          | Contenu                                                                                            |
| --------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [design-system.md](docs/design-system.md)     | Direction artistique « verre spatial » : fenêtre, thèmes, tokens, états et composants              |
| [design-tokens.json](docs/design-tokens.json) | Les tokens (couleurs clair et nuit, typographie, espacements, rayons, ombres, flous), qui font foi |
| [decisions/](docs/decisions/README.md)        | Décisions propres à l'app                                                                          |

## À définir

Langage / toolkit UI (il doit permettre un vrai flou d'arrière-plan, voir le [design system](docs/design-system.md#contrainte-technique)), build system, génération du client API, packaging et distribution.
