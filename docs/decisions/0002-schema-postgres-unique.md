# 0002 — Schéma PostgreSQL unique avec préfixage

- Statut : Accepté. La partie « préfixage » est remplacée par l'[ADR 0005](0005-tablegroups-sans-prefixe.md).

## Contexte

Plusieurs domaines (projets, tickets, diagrammes) partagent la même base. Les schémas PostgreSQL séparés étaient une option pour les isoler.

## Décision

Un seul schéma `public`. Les domaines sont isolés par un préfixage des tables et par des `TableGroup` en DBML.

## Conséquences

- Portabilité vers SQLite ou MySQL préservée.
- Intégration plus simple avec les ORM.
- Le préfixage doit être respecté rigoureusement.
