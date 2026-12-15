# Image Docker

> Vue d'ensemble du déploiement : [docs/deployment/](../../../docs/deployment/README.md).

- `Dockerfile` multi-stage :
  - étape de build : `pnpm install`, puis `tsdown`, qui produit un seul fichier incluant `packages/shared` ;
  - étape d'exécution : image **Node 26 LTS slim**, avec seulement le build, les dépendances de production et les migrations (`drizzle/`).
- Au démarrage, les **migrations Drizzle** sont appliquées avant l'ouverture du port.
- Volume monté sur `ATTACHMENTS_DIR` pour les pièces jointes.

## À définir

Le healthcheck (`/health`), et l'utilisateur non-root dans l'image.
