# Stack technique

Vue d'ensemble. Le **détail et les décisions techniques de chaque app sont dans son dossier** (`apps/<app>/docs/`).

| Module                                 | Stack                                                                       | Détail                                                       |
| -------------------------------------- | --------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Backend & API (`apps/api`)             | Node.js 26 LTS, TypeScript strict, Hono, Drizzle                            | [apps/api/docs/stack.md](../../apps/api/docs/stack.md)       |
| Partagé (`packages/shared`)            | TypeScript, Zod, contrat OpenAPI généré                                     | [packages/shared](../../packages/shared/README.md)           |
| Base de données                        | PostgreSQL (schéma unique `public`)                                         | [database/](../database/README.md)                           |
| Dashboard & Kanban (`apps/ubuntu`)     | Natif Ubuntu : GTK 4 + libadwaita, Rust                                     | [apps/ubuntu/docs/stack.md](../../apps/ubuntu/docs/stack.md) |
| Dashboard & Kanban (`apps/kotlin`)     | Kotlin (Android)                                                            | [apps/kotlin](../../apps/kotlin/README.md)                   |
| Éditeur de diagrammes (`apps/diagram`) | 100 % web, self-hosted, **framework à définir**                             | [apps/diagram](../../apps/diagram/README.md)                 |
| Web (`apps/web`)                       | Web, **à définir** (mise de côté)                                           | [apps/web](../../apps/web/README.md)                         |
| Assistant IA (hypothétique)            | LLM externe + MCP / function calling                                        | [features/ai-assistant.md](../features/ai-assistant.md)      |
| Portfolio (projet séparé)              | Astro statique (rebuild à la demande via ISR ou webhook Dokploy, plus tard) | [features/portfolio-api.md](../features/portfolio-api.md)    |

## Outillage commun

| Besoin                  | Choix                                                                                          |
| ----------------------- | ---------------------------------------------------------------------------------------------- |
| Langage des modules JS  | TypeScript strict, `any` interdit, ESLint + Prettier                                           |
| Gestionnaire de paquets | **pnpm** (JS/TS uniquement). Gradle pour Kotlin, Cargo pour l'app Ubuntu.                      |
| Orchestration           | **pnpm seul** (`--filter`, `-r`), sans Turborepo tant que le nombre de paquets reste faible    |
| Conteneurs              | **Docker Compose** : `compose.dev.yml` (développement), `compose.yml` (production via Dokploy) |

Voir [development/](../development/README.md) et [deployment/](../deployment/README.md).

## À définir

- Le framework de `apps/diagram` et de `apps/web`.
- L'outil de génération des clients Kotlin et Ubuntu (openapi-generator ?).
