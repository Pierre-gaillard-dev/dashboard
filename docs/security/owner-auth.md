# Authentification du propriétaire

Pour l'instant, le dashboard est **mono-utilisateur**.

- Connexion par **Google OAuth**.
- Le backend applique un **filtre strict par email** (whitelist). Tout compte Google dont l'email n'est pas celui du propriétaire est refusé.
- Aucune inscription n'est possible.

```ts
// Principe (côté apps/api)
if (googleUser.email !== process.env.OWNER_EMAIL) {
  // refuser la connexion
}
```

L'email autorisé est fourni par **configuration** (`OWNER_EMAIL`) et n'est jamais écrit en dur.

## Sessions

Modèle de tokens (implémentation : [ADR API 0003](../../apps/api/docs/decisions/0003-auth-arctic-sessions.md)) :

- **access token** : JWT court, envoyé à chaque requête ;
- **refresh token** : opaque, stocké **hashé** dans `Session`, il sert à obtenir un nouvel access token.

Après la connexion, l'API crée une ligne `Session` par appareil ([database/core.md](../database/core.md)). On peut ainsi lister les appareils connectés et en **révoquer un** sans toucher aux autres. Le stockage du token côté client est décrit dans [tokens.md](tokens.md).

## Évolution prévue

À terme, des **utilisateurs tiers** pourront se connecter avec Google, sans aucun droit par défaut, et le propriétaire leur en attribuera manuellement ([web-sharing](../features/web-sharing.md)). La whitelist sera alors remplacée par une table d'utilisateurs avec permissions.

Voir l'[ADR 0004](../decisions/0004-auth-google-whitelist.md).

## À définir

- La durée de vie et la rotation des tokens.
- Le flux OAuth sur les apps natives (PKCE, navigateur système…).
