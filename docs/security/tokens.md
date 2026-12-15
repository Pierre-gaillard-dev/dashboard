# Stockage des tokens par plateforme

## Côté client

| Plateforme                       | Stockage                                                                                                     |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Web (`apps/web`, `apps/diagram`) | Cookies `HttpOnly`, `Secure`, `SameSite`                                                                     |
| Android (`apps/kotlin`)          | `EncryptedSharedPreferences` / Android Keystore                                                              |
| Ubuntu (`apps/ubuntu`)           | Fichier local protégé par les permissions de l'OS (`chmod 600`), ou stockage chiffré (ex. trousseau système) |

Le token ne doit jamais être stocké en clair dans un emplacement accessible à d'autres utilisateurs ou applications.

## Côté serveur

Chaque connexion crée une ligne dans la table **`session`** ([database/core.md](../database/core.md)) :

- seul le **hash** du token est stocké ;
- `platform` et `device_name` permettent d'identifier l'appareil ;
- `revoked_at` permet de révoquer un appareil.
