# Partage web et utilisateurs tiers

> **Statut : mis de côté.** Rien n'est implémenté dans un premier temps, ni table ni route.

## Objectif (à terme)

Donner accès à certains contenus du dashboard à des **utilisateurs tiers**, via une version web simplifiée (`apps/web`).

## Principes retenus

- Pas de liens de partage anonymes : on construira une **vraie gestion des autorisations par utilisateur**.
- Les tiers se connectent avec **Google**, comme le propriétaire.
- Un nouvel utilisateur n'a **aucun droit par défaut**. Le propriétaire lui attribue des droits **manuellement**.

## Impacts à prévoir

- Remplacer la whitelist mono-email par une table d'utilisateurs ([owner-auth](../security/owner-auth.md)), avec le propriétaire comme administrateur.
- Ajouter `user_id` à `session` ([database/core.md](../database/core.md)).
- Ajouter un modèle de permissions (par projet ? par action ?).

## Apps concernées

- `apps/web`, `apps/api`.

## À définir

La granularité des droits (projet, tableau, ticket ; lecture, écriture) et les actions possibles pour un tiers.
