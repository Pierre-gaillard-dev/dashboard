# Monorepo hybride

## Structure

```
dashboard/
├── pnpm-workspace.yaml     # Ne déclare que les modules JS/TS
├── package.json
├── apps/
│   ├── api/                # Backend Node.js + TypeScript strict
│   ├── web/                # Interface web simplifiée (ultérieure)
│   ├── diagram/            # Éditeur de diagrammes (web, self-hosted)
│   ├── ubuntu/             # Application native Ubuntu (GTK 4, Rust, Cargo)
│   └── kotlin/             # Application native Kotlin / Android (Gradle)
├── packages/
│   └── shared/             # Contrats OpenAPI, schémas Zod, types et helpers partagés
└── docs/                   # Documentation transverse
```

L'**éditeur de diagrammes** est l'app `apps/diagram`. C'est une app web JS/TS, déclarée dans le workspace pnpm.

## `apps/`

Chaque dossier est une application déployable ou distribuable. **Chaque app a sa propre doc** (`apps/<app>/README.md`) pour ce qui lui est spécifique : stack, commandes, structure interne, configuration.

## `packages/`

`packages/` contient le code et les contrats **partagés** :

- les **contrats d'API OpenAPI** (`openapi.json` / `openapi.yaml`), source de vérité pour tous les clients ;
- les **schémas Zod**, les types et les helpers partagés entre les modules TS (`apps/api`, `apps/web`, `apps/diagram`).

Voir [packages/shared/README.md](../../packages/shared/README.md).

## Workspace pnpm

- pnpm gère **uniquement** les modules JavaScript/TypeScript : `apps/api`, `apps/web`, `apps/diagram`, `packages/*` (voir `pnpm-workspace.yaml`).
- Les apps natives (`apps/kotlin`, `apps/ubuntu`) gardent **leurs propres outils de build** (Gradle, etc.) et ne sont pas déclarées dans le workspace.
- Les apps natives ne consomment pas les packages TS en tant que dépendances. Elles n'utilisent que le contrat OpenAPI (voir [api-contract.md](api-contract.md)).

Voir l'[ADR 0001](../decisions/0001-monorepo-hybride.md).
