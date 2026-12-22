# apps/ubuntu — App native Ubuntu

Interface native principale (dashboard + Kanban) sur poste Ubuntu.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- **GTK 4 + libadwaita, en Rust** ([stack](docs/stack.md)). Pas de webview.
- Build avec **Cargo**, **hors du workspace pnpm**.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Token stocké dans un fichier protégé (`chmod 600`) ou dans un stockage chiffré ([tokens](../../docs/security/tokens.md)).

## Documentation

| Page                                          | Contenu                                                                                            |
| --------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [stack.md](docs/stack.md)                     | Toolkit, langage, style, build, et ce qui reste à définir                                          |
| [structure.md](docs/structure.md)             | Arborescence prévue, découpage d'un widget, couches et repères GTK                                 |
| [design-system.md](docs/design-system.md)     | Direction artistique « verre spatial » : fenêtre, thèmes, tokens, états et composants              |
| [design-tokens.json](docs/design-tokens.json) | Les tokens (couleurs clair et nuit, typographie, espacements, rayons, ombres, flous), qui font foi |
| [decisions/](docs/decisions/README.md)        | Décisions propres à l'app                                                                          |

## À définir

État de l'app, génération du client API, stockage du jeton, écran Diagrammes, tests, packaging et distribution : voir [stack.md](docs/stack.md#à-définir).
