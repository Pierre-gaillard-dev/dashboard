# Projets & contenu du portfolio

## Objectif

Faire de l'API centrale la **source de contenu** du portfolio. Le portfolio est un **projet séparé** hors de ce dépôt, en **Astro généré en statique**, et dépend de l'API.

## Comportement

- Gestion des projets depuis le dashboard : création avec un nom (qui remplit les traductions `fr` et `en`), blocs de contenu, stack, ordre (`position`), mise en avant (`is_featured`), dates.
- Contenu **multilingue**. **`fr` est la langue par défaut.**
- **Publication** : un projet n'est exposé que si `is_public = true`. L'API n'autorise la publication que si les meta (`meta_title`, `meta_description`) sont remplies.
- Exposition en **lecture seule** des projets publics au portfolio.

## Accès

- Header `X-API-Key`, avec une **clé unique** définie dans les variables d'environnement de l'API, et restriction CORS. Voir [security/external-api-keys.md](../security/external-api-keys.md).

## Rebuild du portfolio

Le portfolio étant statique, il doit être régénéré quand le contenu change. **Plus tard** : ISR, ou webhook Dokploy appelé pour un rebuild à la demande.

## Apps concernées

- `apps/api` : routes publiques et routes d'administration.
- Apps du propriétaire : édition du contenu.
- Portfolio Astro : consommateur externe.

## Hors périmètre (pour l'instant)

- Bloc `carousel` et gestion des médias (upload, hébergement) : à concevoir plus tard.

## Données

[database/projects.md](../database/projects.md)
