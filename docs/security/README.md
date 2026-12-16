# Sécurité & authentification

| Page                                         | Contenu                                                     |
| -------------------------------------------- | ----------------------------------------------------------- |
| [owner-auth.md](owner-auth.md)               | Authentification du propriétaire (Google OAuth + whitelist) |
| [tokens.md](tokens.md)                       | Stockage des tokens par plateforme et sessions              |
| [external-api-keys.md](external-api-keys.md) | Accès des projets externes (clé API par consommateur)       |

## Règles générales

- Aucun secret dans le dépôt : client OAuth, clés LLM, clés API externes, email de la whitelist.
- Toutes les requêtes SQL passent par l'API centrale.
