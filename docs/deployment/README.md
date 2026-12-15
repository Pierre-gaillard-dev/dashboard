# Déploiement

## Cible

Docker Compose (`compose.yml`), déployé avec **Dokploy**.

## Services de `compose.yml`

| Service    | Rôle                   | Persistance               | Détail                                                   |
| ---------- | ---------------------- | ------------------------- | -------------------------------------------------------- |
| `api`      | API centrale           | Volume des pièces jointes | [apps/api/docs/docker.md](../../apps/api/docs/docker.md) |
| `postgres` | PostgreSQL 18 (alpine) | Volume de données         | —                                                        |

- PostgreSQL n'est **pas exposé** à l'extérieur : seule l'API y accède, par le réseau interne du compose.
- La configuration vient de `.env.prod` (`docker compose --env-file .env.prod up -d --build`), ou des variables saisies dans Dokploy. `POSTGRES_USER`, `POSTGRES_PASSWORD` et `POSTGRES_DB` sont obligatoires.
- Variables d'authentification obligatoires en production : `OWNER_EMAIL`, `JWT_SECRET`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `GOOGLE_REDIRECT_URI` (URI de redirection de production déclarée dans Google : [google-oauth.md](../development/google-oauth.md)).

## Sauvegardes

Il faut sauvegarder le **volume PostgreSQL** et le **volume des pièces jointes**.

## À définir

- L'outil et la fréquence des sauvegardes.
