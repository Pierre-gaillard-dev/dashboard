# apps/api — API centrale

Backend **Node.js + TypeScript strict**. C'est le seul point d'accès à la base PostgreSQL et il alimente tous les clients.

> Doc transverse : [docs/](../../docs/README.md) — voir surtout [architecture](../../docs/architecture/README.md), [database](../../docs/database/README.md) et [security](../../docs/security/README.md).

## Responsabilités

- Implémenter le [contrat OpenAPI](../../docs/architecture/api-contract.md) (`packages/`).
- Authentification du propriétaire : Google OAuth + whitelist ([owner-auth](../../docs/security/owner-auth.md)).
- Accès en lecture seule des projets externes avec `X-API-Key` ([external-api-keys](../../docs/security/external-api-keys.md)).
- Domaines : projets / portfolio, tickets / Kanban, diagrammes (et import GitHub).
- Orchestration de l'[assistant IA](../../docs/features/ai-assistant.md) : exécution sécurisée des outils.

## Règles de code

- TypeScript `strict`, `any` interdit (règle ESLint).
- Validation des entrées avec les schémas Zod de `packages/shared`.
- Requêtes SQL paramétrées uniquement.

## Configuration (prévisionnelle)

| Variable | Rôle |
| --- | --- |
| `DATABASE_URL` | Connexion PostgreSQL |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` | OAuth |
| `OWNER_EMAIL` | Email autorisé (whitelist) |
| `LLM_API_KEY` | Fournisseur LLM |

## À définir

Framework HTTP, ORM / migrations, structure des dossiers, commandes (`dev`, `build`, `test`, `lint`).
