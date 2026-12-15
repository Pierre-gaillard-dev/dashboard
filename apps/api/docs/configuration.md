# Configuration

Les variables sont validées par Zod au démarrage (`src/config.ts`). Toute nouvelle variable doit être ajoutée à `.env.example` à la racine.

| Variable | Rôle |
| --- | --- |
| `NODE_ENV` | `development` / `production` |
| `PORT` | Port HTTP |
| `DATABASE_URL` | Connexion PostgreSQL |
| `JWT_SECRET` | Signature des access tokens |
| `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` | OAuth |
| `OWNER_EMAIL` | Email autorisé (whitelist) |
| `PORTFOLIO_API_KEY` | Clé `X-API-Key` du portfolio |
| `DEFAULT_LANGUAGE` | Langue par défaut (`fr`) |
| `GITHUB_APP_ID`, `GITHUB_APP_PRIVATE_KEY` | GitHub App (pressentie) : lecture des diagrammes, commits et PR |
| `ATTACHMENTS_DIR` | Dossier local des pièces jointes (volume persistant) |

## À définir

Taille maximale des pièces jointes, durée de vie des tokens.
