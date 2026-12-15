# AGENTS.md

Instructions pour les agents IA (Codex, Cursor, Copilot, etc.) travaillant sur ce dépôt.

## Documentation

La source de vérité est le dossier [`docs/`](docs/README.md). **Lire [docs/README.md](docs/README.md) avant toute tâche non triviale**, puis la section concernée :

- Architecture et monorepo : [docs/architecture/](docs/architecture/README.md)
- Base de données : [docs/database/](docs/database/README.md)
- Sécurité et authentification : [docs/security/](docs/security/README.md)
- Features : [docs/features/](docs/features/README.md)
- Décisions d'architecture (ADR) : [docs/decisions/](docs/decisions/README.md)

Chaque app (`apps/*`) et chaque package (`packages/*`) a son propre `README.md` pour ce qui lui est spécifique. Le lire avant de modifier le code concerné.

## Règles essentielles

- Monorepo **hybride** : pnpm ne gère que le JS/TS (`apps/api`, `apps/web`, `apps/diagram`, `packages/*`). Les apps natives (`apps/kotlin`, `apps/ubuntu`) gardent leurs propres outils de build.
- Les apps natives ne partagent **aucun code** avec le backend : elles passent uniquement par le **contrat OpenAPI** et HTTP/JSON.
- TypeScript **strict**, `any` interdit (ESLint).
- Base PostgreSQL, **schéma unique `public`**, domaines regroupés par `TableGroup` (pas de préfixe de table). Le schéma de référence est [docs/database/schema.dbml](docs/database/schema.dbml) : toute évolution du modèle commence par lui.
- Ne jamais committer de secrets (clés API, client OAuth, email de la whitelist).

## Maintenance de la doc

Toute modification qui change l'architecture, le modèle de données, la sécurité ou une feature doit mettre à jour la page correspondante dans `docs/` (ou le README de l'app). Une décision structurante → nouvel ADR dans [docs/decisions/](docs/decisions/README.md).
