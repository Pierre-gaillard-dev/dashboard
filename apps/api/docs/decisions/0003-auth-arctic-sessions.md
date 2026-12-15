# 0003 — arctic + sessions maison

- Statut : Accepté

## Contexte

Il faut une connexion Google, une whitelist mono-utilisateur, plusieurs plateformes (web, Android, Ubuntu) et la possibilité de révoquer un appareil. Les solutions « tout-en-un » (better-auth, Auth.js) imposent leurs tables et leur modèle.

## Décision

- **arctic** pour le flux Google OAuth.
- Sessions gérées par l'API :
  - access token **JWT court** (`jose`) ;
  - refresh token **opaque**, stocké **hashé** dans la table `Session`, une ligne par appareil.

## Conséquences

- On garde la maîtrise totale du modèle : whitelist aujourd'hui, utilisateurs et permissions demain.
- Plus de code à écrire et à tester : rotation des refresh tokens, révocation, protection CSRF pour les cookies web.
