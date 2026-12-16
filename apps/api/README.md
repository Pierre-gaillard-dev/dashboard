# apps/api — API centrale

Backend **Node.js 26 LTS + TypeScript strict**, avec **Hono** et **Drizzle**. C'est le seul point d'accès à la base PostgreSQL et il alimente tous les clients.

> Doc transverse : [docs/](../../docs/README.md) — voir surtout le [contrat d'API](../../docs/architecture/api-contract.md), le [modèle de données](../../docs/database/README.md) et la [sécurité](../../docs/security/README.md).

## Responsabilités

- Implémenter le contrat d'API défini dans [`packages/shared`](../../packages/shared/README.md), sous `/v1`.
- Authentification du propriétaire : Google OAuth + whitelist, sessions par appareil ([owner-auth](../../docs/security/owner-auth.md)).
- Accès en lecture seule du portfolio avec `X-API-Key`, sous `/v1/external/portfolio` ([external-api-keys](../../docs/security/external-api-keys.md)).
- Domaines : projets / portfolio, tickets / Kanban (dates automatiques, pièces jointes), diagrammes (lecture GitHub, création de PR ou commit sur la PR ouverte).
- Règles métier non portées par la base : voir [database/README.md](../../docs/database/README.md#règles-portées-par-lapi-pas-par-la-base).

## Démarrage rapide

```bash
docker compose -f compose.dev.yml --env-file .env.dev up -d
pnpm --filter @dashboard/api dev        # http://localhost:3000/docs
```

## État

Implémenté : authentification (Google web et natif, whitelist, sessions par appareil, rotation et révocation), santé, langues, stacks, projets (traductions, blocs, ordre, règle de publication), routes du portfolio (`X-API-Key`), statuts, labels, tickets (sous-tickets, déplacement, dates automatiques, archivage).

À venir : CORS pour les apps web, pièces jointes, diagrammes.

## Documentation de l'API

| Page                                           | Contenu                                        |
| ---------------------------------------------- | ---------------------------------------------- |
| [docs/stack.md](docs/stack.md)                 | Stack technique détaillée                      |
| [docs/structure.md](docs/structure.md)         | Organisation du code et règles de code         |
| [docs/configuration.md](docs/configuration.md) | Variables d'environnement                      |
| [docs/database.md](docs/database.md)           | Schéma Drizzle, migrations, génération du DBML |
| [docs/development.md](docs/development.md)     | Lancer, tester et faire évoluer l'API en local |
| [docs/docker.md](docs/docker.md)               | Image Docker et démarrage en production        |
| [docs/decisions/](docs/decisions/README.md)    | Décisions techniques propres à l'API           |
