# Organisation du code

## Arborescence

```
apps/api/
├── src/
│   ├── index.ts                  # Démarrage : config, migrations, serveur, arrêt propre
│   ├── app.ts                    # createApp(deps) : middlewares, montage des features, /docs, erreurs
│   ├── config.ts                 # Variables d'environnement validées par Zod
│   ├── data/                     # TOUT l'accès aux données (lecture et écriture)
│   │   ├── database/             # PostgreSQL
│   │   │   ├── client.ts         # Client Drizzle, migrations, types Database / Executor
│   │   │   ├── utils.ts          # one(), Patch<T>…
│   │   │   ├── schema/           # Schéma Drizzle, un fichier par domaine (core, projects, tickets, diagrams)
│   │   │   ├── core/             # languages, sessions
│   │   │   ├── projects/         # projects, stacks
│   │   │   └── tickets/          # tickets, statuses, labels
│   │   └── files/                # (plus tard) pièces jointes sur disque local
│   ├── features/                 # Implémentation des routes du contrat (packages/shared)
│   │   ├── auth/                 # /v1/auth/* + middleware requireAuth + sessions (émission, rotation)
│   │   ├── core/                 # /health, /v1/languages
│   │   ├── projects/             # /v1/projects, /v1/stacks
│   │   └── tickets/              # /v1/statuses, /v1/labels, /v1/tickets (+ règle des dates)
│   └── lib/                      # Transverse : deps, errors, logger, router, slug
│       └── auth/                 # google.ts (arctic + vérif ID token), tokens.ts (JWT, refresh token)
├── drizzle/                      # Migrations SQL (générées + seed), commitées
├── scripts/                      # migrate.ts, generate-dbml.ts
├── test/                         # Vitest : unitaires + intégration sur PostgreSQL
├── Dockerfile
├── drizzle.config.ts
├── tsdown.config.ts
└── vitest.config.ts
```

## Les deux couches

| Couche      | Rôle                                                                                                                                                                                                          | Peut importer                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- |
| `data/`     | **Seule** couche qui lit ou écrit des données. Elle ne connaît ni HTTP ni Hono. `data/database/` : client, schéma Drizzle, requêtes par domaine. `data/files/` (plus tard) : fichiers dans `ATTACHMENTS_DIR`. | `drizzle`, `node:fs`, `lib/`       |
| `features/` | Implémente les routes de `packages/shared` : lit la requête validée, applique les règles métier, appelle `data/`, renvoie la réponse du contrat.                                                              | `data/`, `lib/`, `packages/shared` |

Règles, **vérifiées par ESLint** (`no-restricted-imports` sur `src/features/**`) :

- `features/` n'importe **jamais** `drizzle-orm`, `postgres`, `data/database/schema`, `data/database/client` ni `node:fs`. Tout accès passe par une fonction de `data/database/<domaine>/` ou de `data/files/`.
- `data/` ne dépend jamais de `features/`.
- Les lignes de `data/` ne sortent pas telles quelles : `features/` les convertit dans les DTO du contrat (`toProjectDto`, `toTicketDto`…).

## Conventions

- **Dépendances injectées** : `createApp({ config, db, logger, google })`, puis chaque feature reçoit `Deps`. Les tests construisent l'app sur une base de test, avec un faux client Google.
- **Authentification** : `app.use('/v1/*', requireAuth(deps))` protège toutes les routes `/v1` sauf les `publicRoutes` du contrat (`security: []`). Dans un handler protégé, `c.get('auth')` donne `{ sessionId, email }`.
- **Fonctions de `data/`** : premier argument `db: Executor` (la base ou une transaction). Une opération qui touche plusieurs tables ouvre sa transaction **dans `data/`** (ex. `createProject`, `moveTicket`).
- **Mises à jour partielles** : type `Patch<T>` ; une clé `undefined` laisse la colonne inchangée.
- **Erreurs** : lever une `AppError` (`notFound`, `conflict`, `unprocessable` dans `lib/errors.ts`), depuis `features/` ou `data/`. Le gestionnaire de l'app la convertit au format `Error` du contrat. Les violations d'unicité et de clé étrangère PostgreSQL sont traduites dans `data/` (ex. `SLUG_TAKEN`, `PROJECT_IN_USE`).
- **Validation** : faite par `@hono/zod-openapi` avant le handler ; une requête invalide renvoie `400 VALIDATION_ERROR` avec le détail (`lib/router.ts`).

## Règles de code

- TypeScript `strict` (+ `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`), `any` interdit.
- Les routes implémentent les contrats de `packages/shared`. On ne définit jamais de route en dehors du contrat.
- Toutes les routes métier sont sous `/v1`.
- Requêtes SQL paramétrées uniquement (Drizzle ou template `sql`), et seulement dans `data/database/`.
- Toute modification du modèle de données passe par le schéma Drizzle ([database.md](database.md)).

## À définir

L'emplacement des règles métier transverses à plusieurs domaines.
