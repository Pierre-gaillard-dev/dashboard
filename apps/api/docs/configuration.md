# Configuration

Les variables sont validées par Zod au démarrage (`src/config.ts`) : l'API refuse de démarrer si l'une d'elles est invalide. Toute nouvelle variable doit être ajoutée à `.env.example` à la racine.

## Variables actuelles

| Variable           | Défaut                                        | Rôle                                       |
| ------------------ | --------------------------------------------- | ------------------------------------------ |
| `NODE_ENV`         | `development`                                 | `development` / `production` / `test`      |
| `PORT`             | `3000`                                        | Port HTTP                                  |
| `LOG_LEVEL`        | `info`                                        | Niveau de log pino (`silent` en test)      |
| `DATABASE_URL`     | — (obligatoire)                               | Connexion PostgreSQL                       |
| `DEFAULT_LANGUAGE` | `fr`                                          | Langue par défaut du contenu               |
| `API_DOCS_ENABLED` | `true` hors production, `false` en production | Expose `/docs` (Scalar) et `/openapi.json` |

En local, `pnpm dev` lit `.env.dev` à la racine.

## Variables prévues (pas encore utilisées)

| Variable                                    | Rôle                                                            |
| ------------------------------------------- | --------------------------------------------------------------- |
| `JWT_SECRET`                                | Signature des access tokens                                     |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` | OAuth                                                           |
| `OWNER_EMAIL`                               | Email autorisé (whitelist)                                      |
| `PORTFOLIO_API_KEY`                         | Clé `X-API-Key` du portfolio                                    |
| `GITHUB_APP_ID`, `GITHUB_APP_PRIVATE_KEY`   | GitHub App (pressentie) : lecture des diagrammes, commits et PR |
| `ATTACHMENTS_DIR`                           | Dossier local des pièces jointes (volume persistant)            |

## À définir

Taille maximale des pièces jointes, durée de vie des tokens.
