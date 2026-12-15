# 0004 — Vérifier la session en base à chaque requête

- Statut : Accepté. Complète l'[ADR 0003](0003-auth-arctic-sessions.md).

## Contexte

L'access token est un JWT court (15 min). Vérifier seulement sa signature rend l'API sans état, mais une session révoquée (appareil perdu, déconnexion) resterait utilisable jusqu'à l'expiration du token.

## Décision

Le middleware `requireAuth` vérifie la signature du JWT, **puis** que la session `sid` est toujours active en base (non révoquée, non expirée).

## Conséquences

- Révocation et déconnexion prennent effet immédiatement.
- Une requête SQL indexée (clé primaire) de plus par appel : négligeable pour un usage mono-utilisateur.
- Le JWT reste utile : il évite de chercher la session par hash de token et porte l'identité (`sub`, `sid`).
