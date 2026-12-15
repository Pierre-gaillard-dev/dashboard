# Stack technique

| Module | Stack | Rôle |
| --- | --- | --- |
| Backend & API (`apps/api`) | Node.js + TypeScript strict (ESLint interdit `any`) | API centrale qui alimente tous les modules |
| Dashboard & Kanban (`apps/ubuntu`, `apps/kotlin`) | Natif Ubuntu, Kotlin (Android) | Interfaces principales pour le quotidien |
| Web (`apps/web`) | Web, **à définir** | Version simplifiée pour les utilisateurs tiers (mise de côté) |
| Éditeur de diagrammes (`apps/diagram`) | 100 % web, self-hosted | Utilisable seul dans un navigateur pour éditer des schémas |
| Partagé (`packages/shared`) | TypeScript, Zod, OpenAPI | Contrats, schémas, types et helpers |
| Base de données | PostgreSQL (schéma unique `public`) | Base unifiée pour tous les domaines |
| Assistant IA (hypothétique) | LLM externe + MCP / function calling | Piste non conçue |
| Portfolio (projet séparé) | Astro statique (rebuild à la demande via ISR ou webhook Dokploy, plus tard) | Vitrine publique qui consomme l'API |
| Gestionnaire de paquets | pnpm (JS/TS uniquement) ; Gradle pour Kotlin | — |

## À définir

- Le framework HTTP du backend et l'ORM / query builder.
- Le toolkit UI de l'app Ubuntu (GTK, Flutter, Qt…).
- Le framework de `apps/diagram` et de `apps/web`.
- L'hébergement et le déploiement.
