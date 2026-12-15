# Contrat d'API (OpenAPI)

## Principe

La communication entre le backend Node.js et les clients se fait **strictement** :

- par HTTP/JSON ;
- selon une spécification **OpenAPI** (`openapi.json` / `openapi.yaml`) stockée dans `packages/`.

**Aucun fichier de code métier** n'est partagé entre le backend et les apps natives (Kotlin, Ubuntu). Le contrat OpenAPI est la seule interface.

## Rôles

| Acteur | Rôle vis-à-vis du contrat |
| --- | --- |
| `apps/api` | Implémente le contrat. Les validations s'appuient sur les schémas Zod de `packages/shared`. |
| `apps/web`, `apps/diagram` | Consomment les types et schémas TS partagés et/ou le contrat. |
| `apps/kotlin`, `apps/ubuntu` | Consomment uniquement le contrat (génération de client possible). |
| Portfolio (externe) | Consomme le sous-ensemble public en lecture seule. |

## À définir

- Le sens de génération : spec écrite à la main, ou générée depuis les schémas Zod (ex. `zod-to-openapi`).
- L'outillage de génération des clients Kotlin et Ubuntu.
- La stratégie de versionnement de l'API (préfixe `/v1`, etc.).
- L'emplacement exact du fichier de spec dans `packages/`.

Voir l'[ADR 0003](../decisions/0003-contrat-openapi.md).
