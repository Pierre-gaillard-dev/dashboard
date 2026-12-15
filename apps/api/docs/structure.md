# Organisation du code

## Arborescence (prévisionnelle)

```
apps/api/
├── src/
│   ├── index.ts              # Démarrage du serveur
│   ├── app.ts                # Instance Hono, middlewares, montage des routes /v1
│   ├── config.ts             # Variables d'environnement validées par Zod
│   ├── data/                 # TOUT l'accès aux données (lecture et écriture)
│   │   ├── database/         # PostgreSQL
│   │   │   ├── client.ts     # Client Drizzle / connexion
│   │   │   ├── schema/       # Schéma Drizzle, un fichier par domaine (core, projects, tickets, diagrams)
│   │   │   └── <domaine>/    # Fonctions d'accès par domaine (requêtes, insertions, mises à jour)
│   │   └── files/            # (plus tard) Manipulation des fichiers : pièces jointes sur disque local
│   ├── features/             # Implémentation des routes du contrat (packages/shared)
│   │   └── <domaine>/        # Handlers et logique métier du domaine
│   └── lib/                  # Transverse : auth, erreurs, logger…
├── drizzle/                  # Migrations générées par drizzle-kit (commitées)
├── docs/                     # Doc propre à l'API
├── Dockerfile
└── drizzle.config.ts
```

## Les deux couches

| Couche | Rôle | Peut importer |
| --- | --- | --- |
| `data/` | **Seule** couche qui lit ou écrit des données. Elle ne connaît ni HTTP ni Hono. `data/database/` : client, schéma Drizzle, requêtes par domaine. `data/files/` (plus tard) : lecture et écriture des fichiers dans `ATTACHMENTS_DIR`. | `drizzle`, `node:fs`, `lib/` |
| `features/` | Implémente les routes de `packages/shared` : lit la requête validée, applique les règles métier, appelle `data/`, renvoie la réponse du contrat. | `data/`, `lib/`, `packages/shared` |

Règles :

- `features/` n'importe **jamais** `drizzle`, `data/database/schema` ni `node:fs` directement. Tout accès passe par une fonction de `data/database/<domaine>/` ou de `data/files/`.
- `data/` ne dépend jamais de `features/` (la dépendance va dans un seul sens).
- Les types de `data/` (lignes de tables) ne sortent pas tels quels dans les réponses : `features/` les convertit dans les DTO du contrat.

## Règles de code

- TypeScript `strict`, `any` interdit (règle ESLint).
- Les routes implémentent les contrats de `packages/shared`. On ne définit jamais de route en dehors du contrat.
- Toutes les routes sont sous `/v1`.
- Requêtes SQL paramétrées uniquement (Drizzle ou template `sql`), et seulement dans `data/database/`.
- Toute modification du modèle de données passe par le schéma Drizzle ([database.md](database.md)).

## À définir

- L'emplacement des règles métier transverses à plusieurs domaines.
- Le découpage des transactions qui touchent plusieurs fonctions de `data/` (qui ouvre la transaction ?).
