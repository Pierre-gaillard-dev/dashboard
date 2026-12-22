# apps/ubuntu — App native Ubuntu

Interface native principale (dashboard + Kanban) sur poste Ubuntu.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- **GTK 4 + libadwaita, en Rust** ([stack](docs/stack.md)). Pas de webview.
- Build avec **Cargo**, **hors du workspace pnpm**.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Token stocké dans un fichier protégé (`chmod 600`) ou dans un stockage chiffré ([tokens](../../docs/security/tokens.md)).

## Lancer l'app

Prérequis (Ubuntu 26.04) : `rustup`, `build-essential`, `libgtk-4-dev`, `libadwaita-1-dev`, `blueprint-compiler`.

```bash
cargo run
```

En build de debug, trois variables d'environnement aident à vérifier le rendu ([src/dev.rs](src/dev.rs)) :

| Variable                          | Effet                                                                  |
| --------------------------------- | ---------------------------------------------------------------------- |
| `OVERKILL_THEME=nuit`             | Thème au démarrage (`clair`, `nuit`, `systeme`)                        |
| `OVERKILL_NO_BLUR=1`              | Retire tous les flous, pour comparer le coût du rendu                  |
| `OVERKILL_SCREENSHOT=/chemin.png` | Rend la fenêtre dans un PNG, affiche le temps moyen d'un rendu, quitte |

Avant de rendre la main : `cargo fmt`, `cargo clippy` et `blueprint-compiler format src`.

## État

La coque est en place, avec un contenu statique : rien n'est encore branché à l'API et aucun bouton n'agit.

## Documentation

| Page                                          | Contenu                                                                                            |
| --------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [stack.md](docs/stack.md)                     | Toolkit, langage, style, build, et ce qui reste à définir                                          |
| [structure.md](docs/structure.md)             | Arborescence, découpage d'un widget, couches, style et repères GTK                                 |
| [design-system.md](docs/design-system.md)     | Direction artistique « verre spatial » : fenêtre, thèmes, tokens, états et composants              |
| [design-tokens.json](docs/design-tokens.json) | Les tokens (couleurs clair et nuit, typographie, espacements, rayons, ombres, flous), qui font foi |
| [decisions/](docs/decisions/README.md)        | Décisions propres à l'app                                                                          |

## À définir

État de l'app, génération du client API, stockage du jeton, écran Diagrammes, tests, packaging et distribution : voir [stack.md](docs/stack.md#à-définir).
