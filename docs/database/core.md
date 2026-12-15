# Domaine `core`

Les tables transverses, utilisées par tous les domaines.

## `language`

| Champ  | Rôle                           |
| ------ | ------------------------------ |
| `code` | Code de la langue (`fr`, `en`) |
| `name` | Libellé                        |

- La **langue par défaut est `fr`**. Elle est configurée côté API, pas stockée en base.
- Langues initiales : `fr` et `en`.

## `session`

Une ligne par appareil connecté. Elle permet de **révoquer un appareil** (téléphone perdu…) sans toucher aux autres.

| Champ                                      | Rôle                                                          |
| ------------------------------------------ | ------------------------------------------------------------- |
| `token_hash`                               | Hash du refresh token. Le token en clair n'est jamais stocké. |
| `platform`                                 | `web`, `android`, `ubuntu`                                    |
| `device_name`                              | Libellé de l'appareil (affichage)                             |
| `created_at`, `last_used_at`, `expires_at` | Cycle de vie                                                  |
| `revoked_at`                               | Renseigné à la révocation                                     |

Pour l'instant le dashboard est mono-utilisateur, donc il n'y a pas de `user_id`. Il faudra l'ajouter avec la gestion des utilisateurs tiers ([web-sharing](../features/web-sharing.md)).

Voir [security/tokens.md](../security/tokens.md).
