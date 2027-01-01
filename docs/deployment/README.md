# Déploiement

## Cible

Docker Compose (`compose.yml`), déployé avec **Dokploy** à chaque push sur `main`.

## Services de `compose.yml`

| Service    | Rôle                   | Persistance               | Détail                                                   |
| ---------- | ---------------------- | ------------------------- | -------------------------------------------------------- |
| `api`      | API centrale           | Volume des pièces jointes | [apps/api/docs/docker.md](../../apps/api/docs/docker.md) |
| `postgres` | PostgreSQL 18 (alpine) | Volume de données         | —                                                        |

- PostgreSQL n'est **pas exposé** à l'extérieur : seule l'API y accède, par le réseau interne du compose.
- L'API ne publie **aucun port sur l'hôte** : elle n'est joignable que par son domaine, en HTTPS. Le proxy de Dokploy (Traefik) la joint par le réseau Docker. Le domaine se déclare dans Dokploy, sur le service `api` et le port `PORT` (3000 par défaut).
- Hors Dokploy, il faut donc placer un proxy devant l'API, ou lui ajouter un `ports:` dans un fichier de surcharge.
- La configuration vient de `.env.prod` (`docker compose --env-file .env.prod up -d --build`), ou des variables saisies dans Dokploy. `POSTGRES_USER`, `POSTGRES_PASSWORD` et `POSTGRES_DB` sont obligatoires.
- Variables d'authentification obligatoires en production : `OWNER_EMAIL`, `JWT_SECRET`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `GOOGLE_REDIRECT_URI` (URI de redirection de production déclarée dans Google : [google-oauth.md](../development/google-oauth.md)).

## App Ubuntu

L'app Ubuntu n'est pas dans `compose.yml`. Son dépôt apt est une **seconde application Dokploy**, statique, qui sert la branche `apt` du dépôt GitHub sur `apt.pierre-gaillard.dev`. GitHub Actions construit et signe ce dépôt : le serveur ne compile rien et ne détient aucune clé. Elle n'a ni variable ni donnée à sauvegarder.

Détail et mise en place : [apps/ubuntu/docs/distribution.md](../../apps/ubuntu/docs/distribution.md).

## Sauvegardes

Il faut sauvegarder le **volume PostgreSQL** et le **volume des pièces jointes**.

## À définir

- L'outil et la fréquence des sauvegardes.
