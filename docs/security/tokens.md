# Stockage des tokens par plateforme

## Côté client

| Plateforme                       | Stockage                                                                                                                                                                                        |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Web (`apps/web`, `apps/diagram`) | Cookies posés par l'API : le JavaScript n'y a pas accès (voir ci-dessous)                                                                                                                       |
| Android (`apps/kotlin`)          | `EncryptedSharedPreferences` / Android Keystore                                                                                                                                                 |
| Ubuntu (`apps/ubuntu`)           | Trousseau du système (Secret Service) pour le jeton de renouvellement ; le jeton d'accès reste en mémoire ([décision de l'app](../../apps/ubuntu/docs/decisions/0007-session-et-appels-api.md)) |

Le token ne doit jamais être stocké en clair dans un emplacement accessible à d'autres utilisateurs ou applications.

## Cookies web

| Cookie                               | `HttpOnly` | `Secure`      | `SameSite` | `Path`            | Durée                   |
| ------------------------------------ | ---------- | ------------- | ---------- | ----------------- | ----------------------- |
| `access_token`                       | oui        | en production | `Strict`   | `/`               | celle de l'access token |
| `refresh_token`                      | oui        | en production | `Strict`   | `/v1/auth`        | celle du refresh token  |
| `oauth_state`, `oauth_code_verifier` | oui        | en production | `Lax`      | `/v1/auth/google` | 10 min                  |

- `SameSite=Strict` : les cookies de session ne sont jamais envoyés depuis un autre site (protection CSRF).
- `refresh_token` n'est envoyé qu'aux routes d'auth.
- Les cookies OAuth sont en `Lax` car ils doivent revenir sur la redirection depuis Google.

## Côté serveur

Chaque connexion crée une ligne dans la table **`session`** ([database/core.md](../database/core.md)) :

- seul le **hash** du refresh token est stocké ;
- `platform` et `device_name` permettent d'identifier l'appareil ;
- `last_used_at` est mis à jour à chaque refresh ;
- `revoked_at` permet de révoquer un appareil.
