# Accès des projets externes

## Fonctionnement actuel

Le seul projet externe est le portfolio Astro. Il accède à l'API avec :

- une **clé API unique**, définie dans les variables d'environnement de l'API (`PORTFOLIO_API_KEY`, 32 caractères minimum) et transmise dans le header HTTP `X-API-Key` ;
- un accès **en lecture seule** aux **projets publiés**, sous `/v1/external/portfolio/` ([ADR 0008](../decisions/0008-routes-externes.md)).

Règles :

- La clé n'ouvre que `/v1/external/portfolio/*`, jamais les routes du propriétaire (tickets, diagrammes, administration). À l'inverse, la session du propriétaire n'ouvre pas les routes du portfolio.
- La comparaison de la clé se fait en temps constant.
- Sans `PORTFOLIO_API_KEY`, les routes du portfolio répondent `503 PORTFOLIO_NOT_CONFIGURED`.
- **Pas de CORS** : le portfolio appelle l'API **au build** (génération statique), côté serveur. La clé ne doit jamais être envoyée depuis un navigateur.

## Évolution possible

Si d'autres projets externes arrivent, on passera à une table de clés (une clé par projet, stockée hashée, révocable).

## À définir

- La rotation de la clé.
- Le rate limiting.
