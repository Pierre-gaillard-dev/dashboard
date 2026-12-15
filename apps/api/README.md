# apps/api — API centrale

Backend **Node.js + TypeScript strict**. C'est le seul point d'accès à la base PostgreSQL et il alimente tous les clients.

> Doc transverse : [docs/](../../docs/README.md) — voir surtout [architecture](../../docs/architecture/README.md), [database](../../docs/database/README.md) et [security](../../docs/security/README.md).

## Responsabilités

- Implémenter le [contrat OpenAPI](../../docs/architecture/api-contract.md) (`packages/`).
- Authentification du propriétaire : Google OAuth + whitelist ([owner-auth](../../docs/security/owner-auth.md)).
- Accès en lecture seule du portfolio avec `X-API-Key`, clé unique en variable d'environnement ([external-api-keys](../../docs/security/external-api-keys.md)).
- Sessions par appareil (table `Session`).
- Domaines : projets / portfolio, tickets / Kanban (dates automatiques, pièces jointes), diagrammes (lecture GitHub, création de PR ou commit sur la PR ouverte).
- Règles métier non portées par la base : voir [database/README.md](../../docs/database/README.md#règles-portées-par-lapi-pas-par-la-base).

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
| `PORTFOLIO_API_KEY` | Clé `X-API-Key` du portfolio |
| `DEFAULT_LANGUAGE` | Langue par défaut (`fr`) |
| `GITHUB_APP_ID`, `GITHUB_APP_PRIVATE_KEY` | GitHub App (pressentie) : lecture des diagrammes, commits et PR |
| `ATTACHMENTS_DIR` | Dossier local des pièces jointes (volume persistant) |

## À définir

Framework HTTP, ORM / migrations, taille maximale des pièces jointes, structure des dossiers, commandes (`dev`, `build`, `test`, `lint`).
