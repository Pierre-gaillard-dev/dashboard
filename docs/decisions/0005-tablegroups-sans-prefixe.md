# 0005 — TableGroups sans préfixe de table

- Statut : Accepté. Remplace la partie « préfixage » de l'[ADR 0002](0002-schema-postgres-unique.md).

## Contexte

L'ADR 0002 prévoyait de préfixer les tables par domaine (ex. `Kanban_Ticket`). À l'usage, ces préfixes alourdissent les noms sans apporter plus que les `TableGroup` du DBML.

## Décision

Les domaines sont isolés **uniquement par des `TableGroup`** (`core`, `projects`, `tickets`, `diagrams`), sans préfixe de table. Le schéma unique `public` est conservé.

## Conséquences

- Noms courts : `Ticket`, `Status`, `Label`, `Diagram`.
- Les noms génériques (`Status`, `Label`) sont réservés au domaine `tickets`. Un autre domaine qui aurait besoin d'un concept similaire devra utiliser un nom qualifié (ex. `Deployment_status`).
- Le fichier de référence est [docs/database/schema.dbml](../database/schema.dbml).
