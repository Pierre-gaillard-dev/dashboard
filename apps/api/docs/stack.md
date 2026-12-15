# Stack technique de l'API

| Besoin | Choix | Notes |
| --- | --- | --- |
| Runtime | **Node.js 26 LTS** (« Lithium ») | Version figée dans `engines`, `.nvmrc` et l'image Docker |
| Framework HTTP | **Hono** + **`@hono/zod-openapi`** (serveur : `@hono/node-server`) | [ADR 0001](decisions/0001-hono-zod-openapi.md) |
| Validation | **Zod** | Schémas du contrat dans `packages/shared` |
| Base de données | **Drizzle ORM** + **drizzle-kit** | [ADR 0002](decisions/0002-drizzle.md) |
| Authentification | **arctic** (Google OAuth) + **jose** (JWT) | [ADR 0003](decisions/0003-auth-arctic-sessions.md) |
| Logs | **pino** | Logs JSON |
| Configuration | Variables d'environnement **validées par Zod** au démarrage | L'API refuse de démarrer si la config est invalide |
| Tests | **Vitest** | Intégration sur un vrai PostgreSQL |
| Lint / format | **ESLint** (typescript-eslint `strictTypeChecked`, `any` interdit) + **Prettier** | |
| Développement | **tsx watch** | |
| Build | **tsdown** | Un seul fichier qui inclut `packages/shared` |
