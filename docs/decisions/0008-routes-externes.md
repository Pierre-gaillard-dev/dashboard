# 0008 — Routes des projets externes sous `/v1/external/<consommateur>`

- Statut : Accepté.

## Contexte

Le portfolio Astro, projet séparé, lit les projets publiés. Il ne s'authentifie pas comme le propriétaire (Google OAuth) mais avec une clé API. Il fallait choisir où exposer ces routes, et si un CORS était nécessaire.

## Décision

- Les routes d'un projet externe sont regroupées sous **`/v1/external/<consommateur>/`** (ex. `/v1/external/portfolio/projects`), séparées des routes du propriétaire et versionnées comme elles.
- Chaque consommateur a **sa propre clé** (`X-API-Key`), qui n'ouvre que son préfixe. La session du propriétaire n'y donne pas accès, et la clé n'ouvre aucune autre route.
- Chaque consommateur a ses **propres DTO**, taillés pour son usage (contenu déjà traduit, pas de champs d'administration), plutôt que de réutiliser ceux du dashboard.
- **Pas de CORS** : le portfolio est généré en statique et appelle l'API **au build**, côté serveur. La clé ne doit jamais être envoyée depuis un navigateur.

## Conséquences

- Ajouter un consommateur = un nouveau préfixe, une nouvelle clé, un middleware et ses DTO, sans toucher aux routes existantes.
- Si un consommateur doit un jour appeler l'API depuis un navigateur, il faudra un CORS limité à son préfixe, et un autre mécanisme qu'une clé secrète.
