# Configuration

Les variables sont validées par Zod au démarrage (`src/config.ts`) : l'API refuse de démarrer si l'une d'elles est invalide. Une variable vide (`NOM=`) est traitée comme absente. Toute nouvelle variable doit être ajoutée à `.env.example` à la racine.

En local, `pnpm dev` lit `.env.dev` à la racine.

## Général

| Variable           | Défaut                                        | Rôle                                       |
| ------------------ | --------------------------------------------- | ------------------------------------------ |
| `NODE_ENV`         | `development`                                 | `development` / `production` / `test`      |
| `PORT`             | `3000`                                        | Port HTTP                                  |
| `LOG_LEVEL`        | `info`                                        | Niveau de log pino (`silent` en test)      |
| `DATABASE_URL`     | — (obligatoire)                               | Connexion PostgreSQL                       |
| `DEFAULT_LANGUAGE` | `fr`                                          | Langue par défaut du contenu               |
| `API_DOCS_ENABLED` | `true` hors production, `false` en production | Expose `/docs` (Scalar) et `/openapi.json` |

## Authentification

| Variable                                                          | Défaut                           | Rôle                                                                                                                                                 |
| ----------------------------------------------------------------- | -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `OWNER_EMAIL`                                                     | — (obligatoire)                  | Seul compte Google autorisé (comparé sans tenir compte de la casse)                                                                                  |
| `JWT_SECRET`                                                      | — (obligatoire, ≥ 32 caractères) | Signature des access tokens. Générer : `openssl rand -base64 48`                                                                                     |
| `ACCESS_TOKEN_TTL_SECONDS`                                        | `900`                            | Durée de vie de l'access token                                                                                                                       |
| `REFRESH_TOKEN_TTL_DAYS`                                          | `30`                             | Durée de vie (glissante) du refresh token                                                                                                            |
| `AUTH_SUCCESS_REDIRECT`                                           | `/v1/auth/me`                    | Redirection du navigateur après la connexion web                                                                                                     |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `GOOGLE_REDIRECT_URI` | —                                | Client OAuth « Application Web ». Les trois ensemble ; **obligatoires en production**. Sans eux, la connexion web répond `503 GOOGLE_NOT_CONFIGURED` |
| `GOOGLE_NATIVE_CLIENT_IDS`                                        | —                                | Client IDs Android / desktop acceptés comme audience des ID tokens (liste séparée par des virgules)                                                  |

## Projets externes

| Variable            | Défaut | Rôle                                                                                                                                                   |
| ------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `PORTFOLIO_API_KEY` | —      | Clé `X-API-Key` des routes `/v1/external/portfolio` (≥ 32 caractères). Sans elle : `503 PORTFOLIO_NOT_CONFIGURED`. Générer : `openssl rand -base64 48` |

Mise en place côté Google : [docs/development/google-oauth.md](../../../docs/development/google-oauth.md).

## Pièces jointes

| Variable               | Défaut                | Rôle                                                                                                                          |
| ---------------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `ATTACHMENTS_DIR`      | `storage/attachments` | Dossier des fichiers joints aux tickets. Un chemin relatif part du dossier de lancement. En production : un volume persistant |
| `ATTACHMENT_MAX_BYTES` | `20971520` (20 Mo)    | Poids maximal d'un fichier joint. Au-delà : `413 ATTACHMENT_TOO_LARGE`                                                        |

Règles des pièces jointes : [docs/database/tickets.md](../../../docs/database/tickets.md#ticket_attachment).

## Prévues (pas encore utilisées)

| Variable                                  | Rôle                                                            |
| ----------------------------------------- | --------------------------------------------------------------- |
| `GITHUB_APP_ID`, `GITHUB_APP_PRIVATE_KEY` | GitHub App (pressentie) : lecture des diagrammes, commits et PR |
