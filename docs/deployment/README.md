# Déploiement

## Cible

Docker Compose (`compose.yml`), déployé avec **Dokploy**.

## Services de `compose.yml`

| Service | Rôle | Persistance | Détail |
| --- | --- | --- | --- |
| `api` | API centrale | Volume des pièces jointes | [apps/api/docs/docker.md](../../apps/api/docs/docker.md) |
| `postgres` | PostgreSQL | Volume de données | — |

- PostgreSQL n'est **pas exposé** à l'extérieur : seule l'API y accède, par le réseau interne du compose.
- La configuration vient de `.env.prod`, ou des variables saisies dans Dokploy.

## Sauvegardes

Il faut sauvegarder le **volume PostgreSQL** et le **volume des pièces jointes**.

## À définir

- La version de PostgreSQL.
- L'outil et la fréquence des sauvegardes.
