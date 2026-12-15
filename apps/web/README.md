# apps/web — Web simplifié (partage)

Interface web **simplifiée** pour donner accès à des **utilisateurs tiers** (connexion Google, droits attribués manuellement). **Mise de côté pour l'instant.**

> Doc transverse : [docs/](../../docs/README.md). Feature : [web-sharing](../../docs/features/web-sharing.md).

⚠️ L'**éditeur de diagrammes** n'est **pas** cette app : c'est `apps/diagram` ([README](../diagram/README.md)).

## Points clés

- Module JS/TS, déclaré dans le workspace pnpm.
- Consomme les types et schémas de `packages/shared`.
- Session du propriétaire : cookies `HttpOnly`, `Secure`, `SameSite` ([tokens](../../docs/security/tokens.md)).

## À définir

Framework, modèle de permissions, commandes.
