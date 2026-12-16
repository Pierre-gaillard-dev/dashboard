# Projets & contenu du portfolio

## Objectif

Faire de l'API centrale la **source de contenu** du portfolio. Le portfolio est un **projet séparé** hors de ce dépôt, en **Astro généré en statique**, et dépend de l'API.

## Comportement

- Gestion des projets depuis le dashboard : création avec un nom (qui remplit les traductions `fr` et `en`), blocs de contenu, stack, ordre (`position`), mise en avant (`is_featured`), dates.
- Contenu **multilingue**. **`fr` est la langue par défaut.**
- **Publication** : un projet n'est exposé que si `is_public = true`. L'API n'autorise la publication que si les meta (`meta_title`, `meta_description`) sont remplies.
- Exposition en **lecture seule** des projets publiés au portfolio.

## Routes du portfolio

Sous `/v1/external/portfolio/` ([ADR 0008](../decisions/0008-routes-externes.md)). Le contenu est renvoyé **déjà traduit** dans la langue demandée (`?lang=`, par défaut la langue par défaut de l'API).

| Route                                        | Contenu                                                                                                     |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `GET /v1/external/portfolio/projects`        | Projets publiés dans la langue, triés par `position` : slug, titre, meta, URLs, dates, `isFeatured`, stacks |
| `GET /v1/external/portfolio/projects/{slug}` | Page d'un projet (slug **de la langue demandée**) : la même chose, ses blocs et ses autres langues publiées |

Règles par langue :

- Un projet apparaît dans une langue seulement si sa traduction dans cette langue est **complète** (`meta_title` et `meta_description`).
- Un bloc sans traduction dans la langue demandée est omis de la page.
- `alternates` liste les autres langues publiées du projet, avec leur slug (liens `hreflang`).

## Accès

- Header `X-API-Key`, avec une **clé unique** définie dans les variables d'environnement de l'API. **Pas de CORS** : le portfolio appelle l'API au build. Voir [security/external-api-keys.md](../security/external-api-keys.md).

## Rebuild du portfolio

Le portfolio étant statique, il doit être régénéré quand le contenu change. **Plus tard** : ISR, ou webhook Dokploy appelé pour un rebuild à la demande.

## Apps concernées

- `apps/api` : routes publiques et routes d'administration.
- Apps du propriétaire : édition du contenu.
- Portfolio Astro : consommateur externe.

## Hors périmètre (pour l'instant)

- Bloc `carousel` et gestion des médias (upload, hébergement) : à concevoir plus tard.

## Données

[database/projects.md](../database/projects.md)
