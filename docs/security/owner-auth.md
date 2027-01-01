# Authentification du propriétaire

Pour l'instant, le dashboard est **mono-utilisateur** : seul le compte Google `OWNER_EMAIL` (email vérifié par Google) peut se connecter. Aucune inscription n'est possible. L'email est fourni par **configuration** et n'est jamais écrit en dur.

## Deux flux de connexion

### Web (`apps/web`, `apps/diagram`) : redirection gérée par l'API

```
navigateur ──GET /v1/auth/google/login──► API ──302──► Google (PKCE, state)
navigateur ◄──302 AUTH_SUCCESS_REDIRECT── API ◄──GET /v1/auth/google/callback?code&state── Google
                 + cookies access_token / refresh_token
```

1. `GET /v1/auth/google/login` : l'API génère `state` et `code_verifier` (PKCE), les garde 10 min en cookies `HttpOnly` (`SameSite=Lax`, chemin `/v1/auth/google`), puis redirige vers Google.
2. `GET /v1/auth/google/callback` : l'API vérifie le `state`, échange le code, contrôle l'email, crée une session `web`, pose les cookies de session et redirige vers `AUTH_SUCCESS_REDIRECT`.

### Natif (`apps/kotlin`, `apps/ubuntu`) : échange d'un ID token

1. L'app obtient elle-même un **ID token Google** :
   - Android : Credential Manager (« Sign in with Google ») ;
   - Ubuntu : navigateur système + redirection loopback (`http://127.0.0.1:<port>`) avec PKCE, client OAuth « Application de bureau ».
2. `POST /v1/auth/google/token` avec `{ idToken, platform, deviceName }`.
3. L'API vérifie la **signature** de l'ID token (clés publiques de Google), son émetteur, son **audience** (un des client IDs configurés) et son expiration, puis contrôle l'email.
4. Elle renvoie `accessToken` et `refreshToken` dans le corps. L'app les stocke de façon sécurisée ([tokens.md](tokens.md)).

La configuration des clients OAuth côté Google est décrite dans [development/google-oauth.md](../development/google-oauth.md).

## Sessions et tokens

| Token         | Forme                                                       | Durée                                         | Transport                                                           |
| ------------- | ----------------------------------------------------------- | --------------------------------------------- | ------------------------------------------------------------------- |
| Access token  | JWT HS256 (`sub` = email, `sid` = id de session)            | 15 min (`ACCESS_TOKEN_TTL_SECONDS`)           | `Authorization: Bearer` (natif) ou cookie `access_token` (web)      |
| Refresh token | Opaque, 256 bits, stocké **hashé** (SHA-256) dans `session` | 30 jours glissants (`REFRESH_TOKEN_TTL_DAYS`) | Corps de `/v1/auth/refresh` (natif) ou cookie `refresh_token` (web) |

- **Une session par appareil** (table `session`, [database/core.md](../database/core.md)).
- **Rotation** : chaque `POST /v1/auth/refresh` remplace le refresh token. L'ancien est refusé, y compris en cas de deux refresh simultanés.
- **Révocation immédiate** : à chaque requête, l'API vérifie la signature du JWT **et** que la session est toujours active en base. Révoquer un appareil (`DELETE /v1/auth/sessions/{id}`) ou se déconnecter (`POST /v1/auth/logout`) prend effet tout de suite.
- `GET /v1/auth/sessions` liste les appareils connectés (`current` marque celui de la requête). `GET /v1/auth/me` renvoie l'email, le nom du compte et la session courants.

## Nom du compte

La connexion demande à Google les scopes `openid`, `email` et `profile`. L'API lit dans l'ID token le prénom (`given_name`), à défaut le nom complet (`name`), et le garde avec la session (`session.account_name`, [database/core.md](../database/core.md)). `GET /v1/auth/me` le renvoie dans `name`, ou `null` si la session n'en a pas. Une app native doit demander elle-même le scope `profile` pour que son ID token porte le nom.

## Routes protégées

Toutes les routes `/v1` exigent une session, **sauf** celles déclarées `security: []` dans le contrat : connexion Google (web et natif) et refresh. `/health`, `/docs` et `/openapi.json` sont hors `/v1` et publiques. Sans session valide : `401`.

## Évolution prévue

À terme, des **utilisateurs tiers** pourront se connecter avec Google, sans aucun droit par défaut, et le propriétaire leur en attribuera manuellement ([web-sharing](../features/web-sharing.md)). La whitelist sera alors remplacée par une table d'utilisateurs avec permissions.

Voir l'[ADR 0004](../decisions/0004-auth-google-whitelist.md).

## À définir

- La détection de réutilisation d'un refresh token déjà remplacé (révoquer toute la session dans ce cas).
- La configuration CORS pour les apps web servies depuis une autre origine que l'API.
