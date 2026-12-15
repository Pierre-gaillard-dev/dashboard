# Documentation — Dashboard Overkill

## Vision

Dashboard Overkill est un **super-dashboard personnel** qui centralise dans une même infrastructure :

1. **Le dashboard central et le gestionnaire de tickets (Kanban)** : le cœur du système, avec l'API centrale, la base de données unifiée et un Kanban de type Trello.
2. **Le lecteur et éditeur de diagrammes SQL** : un outil web self-hosted pour visualiser et éditer des schémas de base de données.
3. **L'alimentation du portfolio** : le portfolio (Astro) est un **projet séparé**. Il consomme l'API centrale pour récupérer ses projets et ses contenus.

Un assistant IA (chatbot avec outils / MCP) est envisagé, sans conception pour l'instant.

## Sommaire

| Dossier                                 | Contenu                                                                        |
| --------------------------------------- | ------------------------------------------------------------------------------ |
| [architecture/](architecture/README.md) | Vue d'ensemble, monorepo, contrat d'API, stack technique                       |
| [database/](database/README.md)         | Modèle de données ([schema.dbml](database/schema.dbml)), conventions, domaines |
| [security/](security/README.md)         | Authentification du propriétaire, tokens par plateforme, clés API externes     |
| [features/](features/README.md)         | Une page par feature                                                           |
| [development/](development/README.md)   | Lancer le projet en local                                                      |
| [deployment/](deployment/README.md)     | Déploiement en production (Docker, Dokploy)                                    |
| [decisions/](decisions/README.md)       | Décisions d'architecture (ADR)                                                 |
| [glossary.md](glossary.md)              | Glossaire                                                                      |

## Docs des apps et packages

Ce qui ne concerne qu'une app ou un package (stack, décisions techniques, structure interne, configuration, scripts) est documenté **dans son dossier** : `README.md` comme point d'entrée, et `docs/` si besoin.

| Élément                               | Doc                                                                                       |
| ------------------------------------- | ----------------------------------------------------------------------------------------- |
| API backend                           | [apps/api/README.md](../apps/api/README.md) + [apps/api/docs/](../apps/api/docs/stack.md) |
| Web (utilisateurs tiers, mis de côté) | [apps/web/README.md](../apps/web/README.md)                                               |
| App native Ubuntu                     | [apps/ubuntu/README.md](../apps/ubuntu/README.md)                                         |
| App native Kotlin (Android)           | [apps/kotlin/README.md](../apps/kotlin/README.md)                                         |
| Éditeur de diagrammes                 | [apps/diagram/README.md](../apps/diagram/README.md)                                       |
| Package partagé                       | [packages/shared/README.md](../packages/shared/README.md)                                 |

## Conventions de la doc

- Langue : français.
- `docs/` contient ce qui est **transverse** (vision, architecture globale, modèle de données, sécurité, features, décisions qui touchent plusieurs apps).
- Ce qui est propre à une app (stack, choix de librairies, structure du code, configuration, ADR techniques) va dans `apps/<app>/docs/`.
- Les points non tranchés sont marqués **« À définir »**.
- Décision transverse → ADR dans [decisions/](decisions/README.md) ; décision propre à une app → `apps/<app>/docs/decisions/`.
