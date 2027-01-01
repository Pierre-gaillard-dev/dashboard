# Configurer Google OAuth

À faire une fois dans la [Google Cloud Console](https://console.cloud.google.com/), projet dédié au dashboard.

## 1. Écran de consentement

« API et services » → « Écran de consentement OAuth » :

- type **Externe**, statut **En test** : suffisant pour un usage personnel ;
- ajouter ton adresse Google dans les **utilisateurs test** ;
- scopes : `openid`, `email`, `profile` (le nom affiché dans les apps).

## 2. Client « Application Web » (connexion web, et audience par défaut)

« Identifiants » → « Créer des identifiants » → « ID client OAuth » → **Application Web** :

- URI de redirection autorisés :
  - dev : `http://localhost:3000/v1/auth/google/callback`
  - prod : `https://<domaine-api>/v1/auth/google/callback`

Reporter dans `.env.dev` / `.env.prod` :

```
GOOGLE_CLIENT_ID=<id>.apps.googleusercontent.com
GOOGLE_CLIENT_SECRET=<secret>
GOOGLE_REDIRECT_URI=http://localhost:3000/v1/auth/google/callback
OWNER_EMAIL=<ton adresse Google>
```

Test : ouvrir http://localhost:3000/v1/auth/google/login dans le navigateur. Après la connexion, la redirection vers `/v1/auth/me` affiche l'email et la session.

## 3. Clients natifs (quand les apps existeront)

- **Android** : client **Android** (nom de package + empreinte SHA-1 du certificat de signature). Avec Credential Manager, l'app demande un ID token dont l'audience est le client **Web** : `GOOGLE_CLIENT_ID` suffit alors.
- **Ubuntu** : client **Application de bureau** (redirection loopback + PKCE). Ajouter son ID dans `GOOGLE_NATIVE_CLIENT_IDS`, puis son ID et son secret dans `apps/ubuntu/.env` ([README de l'app](../../apps/ubuntu/README.md#lancer-lapp)).

`GOOGLE_NATIVE_CLIENT_IDS` (liste séparée par des virgules) ajoute des audiences acceptées pour les ID tokens envoyés à `POST /v1/auth/google/token`.
