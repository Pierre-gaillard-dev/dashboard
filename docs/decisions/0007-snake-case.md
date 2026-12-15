# 0007 — Noms en base en snake_case

- Statut : Accepté. Précise l'[ADR 0005](0005-tablegroups-sans-prefixe.md) sur la casse des noms.

## Contexte

Le modèle initial (DBML écrit à la main) utilisait des noms de tables avec majuscules (`Project`, `Tx_project`, `Ticket`). En PostgreSQL, un nom avec majuscules doit être entouré de guillemets dans chaque requête SQL écrite à la main, sinon il est converti en minuscules.

## Décision

Tables, colonnes, enums et contraintes sont en **snake_case** (`project`, `tx_project`, `ticket_label`). Le code TypeScript reste en camelCase : Drizzle convertit automatiquement (`casing: 'snake_case'`).

## Conséquences

- Le SQL écrit à la main (migrations, requêtes récursives, psql) n'a pas besoin de guillemets.
- Le DBML généré (`docs/database/schema.dbml`) montre les noms réels de la base.
