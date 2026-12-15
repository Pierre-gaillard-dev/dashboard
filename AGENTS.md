# AGENTS.md

Instructions pour les agents IA (Codex, Cursor, Copilot, etc.) travaillant sur ce dépôt.

## Documentation

La source de vérité est le dossier [`docs/`](docs/README.md). **Lire [docs/README.md](docs/README.md) avant toute tâche non triviale**, puis la section concernée :

- Architecture et monorepo : [docs/architecture/](docs/architecture/README.md)
- Base de données : [docs/database/](docs/database/README.md)
- Sécurité et authentification : [docs/security/](docs/security/README.md)
- Features : [docs/features/](docs/features/README.md)
- Décisions d'architecture (ADR) : [docs/decisions/](docs/decisions/README.md)

Chaque app (`apps/*`) et chaque package (`packages/*`) a son propre `README.md` (et un dossier `docs/` si besoin) pour ce qui lui est spécifique. Le lire avant de modifier le code concerné.

## Règles essentielles

- Monorepo **hybride** : pnpm ne gère que le JS/TS (`apps/api`, `apps/web`, `apps/diagram`, `packages/*`). Les apps natives (`apps/kotlin`, `apps/ubuntu`) gardent leurs propres outils de build.
- Les apps natives ne partagent **aucun code** avec le backend : elles passent uniquement par le **contrat OpenAPI** et HTTP/JSON.
- Chaque app documente sa stack, sa structure et ses décisions techniques dans `apps/<app>/docs/` (ex. [apps/api/docs/](apps/api/docs/stack.md)). Ne pas mettre ces détails dans `docs/`.
- TypeScript **strict**, `any` interdit (ESLint).
- Le contrat d'API est écrit en **Zod** dans `packages/shared`. `openapi.yaml` est **généré** : ne jamais le modifier à la main. Routes sous `/v1`.
- Base PostgreSQL, **schéma unique `public`**, domaines regroupés par `TableGroup` (pas de préfixe de table). Le schéma **Drizzle** de l'API fait foi ([apps/api/docs/database.md](apps/api/docs/database.md)). [docs/database/schema.dbml](docs/database/schema.dbml) en est généré : ne pas le modifier à la main.
- Ne jamais committer de secrets (clés API, client OAuth, email de la whitelist).

## Vérifications

Avant de rendre la main : `pnpm check` (format, types, lint, contrat OpenAPI à jour) et `pnpm test` (PostgreSQL de dev lancé : `docker compose -f compose.dev.yml --env-file .env.dev up -d`). Après une modification du contrat : `pnpm generate`. Après une modification du schéma Drizzle : voir [apps/api/docs/database.md](apps/api/docs/database.md).

## Maintenance de la doc

Toute modification qui change l'architecture, le modèle de données, la sécurité ou une feature doit mettre à jour la page correspondante dans `docs/` (ou le README de l'app). Une décision transverse → nouvel ADR dans [docs/decisions/](docs/decisions/README.md) ; une décision propre à une app → `apps/<app>/docs/decisions/`.
