# Développement de l'API

> Prérequis et mise en place générale : [docs/development/](../../../docs/development/README.md).

## Lancer

```bash
docker compose -f compose.dev.yml up -d   # PostgreSQL (depuis la racine)
pnpm --filter <api> dev                   # API en watch (tsx)
```

Les commandes exactes seront fixées une fois le squelette créé.

## Tests

- **Vitest**.
- Les tests d'intégration utilisent le PostgreSQL du compose de dev, avec une base dédiée aux tests.

## Faire évoluer l'API

- **Contrat** : modifier les schémas et les routes dans `packages/shared`, régénérer `openapi.yaml`, puis implémenter le handler ici.
- **Modèle de données** : voir [database.md](database.md).
