# Accès des projets externes

## Fonctionnement actuel

Le seul projet externe est le portfolio Astro. Il accède à l'API avec :

- une **clé API unique**, définie dans les variables d'environnement de l'API (`PORTFOLIO_API_KEY`) et transmise dans le header HTTP `X-API-Key` ;
- une **restriction CORS** aux origines du portfolio ;
- un accès **en lecture seule** aux **données publiques** (projets `is_public = true`).

La clé ne donne jamais accès aux routes du propriétaire (tickets, diagrammes, administration). La comparaison de la clé se fait en temps constant.

## Évolution possible

Si d'autres projets externes arrivent, on passera à une table de clés (une clé par projet, stockée hashée, révocable).

## À définir

- La rotation de la clé.
- Le rate limiting.
