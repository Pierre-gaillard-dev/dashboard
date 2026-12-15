# 0003 — Contrat OpenAPI

- Statut : Accepté

## Contexte

Les apps natives (Kotlin, Ubuntu) ne peuvent pas consommer de code TypeScript partagé.

## Décision

La communication backend ↔ clients se fait strictement en HTTP/JSON, selon une spécification OpenAPI stockée dans `packages/`. Aucun code métier n'est partagé avec les apps natives.

## Conséquences

- Le contrat est la source de vérité. Toute évolution de l'API passe par lui.
- Il est possible de générer des clients typés pour Kotlin et Ubuntu.
- Il faut garder la spec et les schémas Zod synchronisés.
