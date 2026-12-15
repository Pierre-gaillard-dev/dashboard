# 0004 — Google OAuth + whitelist d'email

- Statut : Accepté

## Contexte

Le dashboard est personnel. Il ne doit exister aucun compte tiers.

## Décision

L'authentification se fait par Google OAuth. Le backend applique un filtre strict sur l'email du propriétaire. Les projets externes utilisent une clé API en lecture seule.

## Conséquences

- Pas de gestion d'utilisateurs, de rôles ni d'inscription.
- Le partage web avec des tiers ([web-sharing](../features/web-sharing.md)) demandera un mécanisme séparé.
