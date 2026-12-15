# apps/diagram — Éditeur de diagrammes

Lecteur et éditeur de diagrammes **100 % web et self-hosted**. On l'utilise seul, depuis n'importe quel navigateur, pour visualiser et éditer des schémas de base de données et des diagrammes libres.

> Doc transverse : [docs/](../../docs/README.md). Feature : [diagram-editor](../../docs/features/diagram-editor.md). Données : [database/diagrams](../../docs/database/diagrams.md).

## Responsabilités

- Afficher et éditer les diagrammes :
  - **DBML** : schémas de base de données ;
  - **freeform** : MCD, MPD, cas d'utilisation…
- Charger un diagramme depuis un **dépôt GitHub** (branche de la PR active si elle est ouverte, sinon branche de référence) ou depuis la base (`raw_content`).
- Proposer une modification d'un diagramme GitHub en **créant une PR**, ou en ajoutant un commit à la PR déjà ouverte.
- Enregistrer la **disposition** des éléments (coordonnées X, Y) dans `layout_metadata`.
- Sauvegarde **explicite** (bouton « Save »). Seule la dernière version est gardée.
- Rattachement optionnel à un projet.

## Points clés

- Module JS/TS, déclaré dans le workspace pnpm (`pnpm-workspace.yaml`).
- Passe uniquement par `apps/api` (jamais d'accès direct à la base), selon le [contrat OpenAPI](../../docs/architecture/api-contract.md).
- Consomme les types et schémas Zod de `packages/shared`.
- Authentification du propriétaire (Google OAuth + whitelist), session en cookie `HttpOnly`, `Secure`, `SameSite` ([tokens](../../docs/security/tokens.md)).

## À définir

Framework front, moteur de rendu et d'édition (canvas, SVG, lib existante), confirmation de la GitHub App, commandes (`dev`, `build`, `test`, `lint`), déploiement self-hosted.
