# Domaine `diagrams` — Diagrammes

## Table `diagram`

| Champ                                         | Rôle                                                                            |
| --------------------------------------------- | ------------------------------------------------------------------------------- |
| `title`                                       | Titre                                                                           |
| `type`                                        | `dbml` ou `freeform` (canvas libre type draw.io : MCD, MPD, cas d'utilisation…) |
| `source`                                      | `github` ou `database`                                                          |
| `project_id`                                  | Projet de rattachement, **optionnel**                                           |
| `github_repo`, `github_path`, `github_branch` | Emplacement du fichier si `source = github`                                     |
| `github_active_pr`                            | Numéro de la PR de modification en cours                                        |
| `raw_content`                                 | Contenu si `source = database`                                                  |
| `layout_metadata`                             | Positionnement des éléments (JSONB)                                             |

## Structure et positionnement

On sépare la structure de la mise en page, comme HTML et CSS :

- **Structure** : le contenu du diagramme.
  - `dbml` : le texte DBML.
  - `freeform` : un JSON de nœuds et de liens, sans coordonnées.
  - Elle se trouve dans `raw_content` (source `database`) ou dans le fichier GitHub (source `github`).
- **Positionnement** : `layout_metadata`, toujours en base. Il associe l'identifiant de chaque élément (nom de table pour le DBML, id de nœud pour le freeform) à ses coordonnées (X, Y) et à d'éventuelles infos visuelles.

Intérêt : un fichier DBML sur GitHub reste un DBML standard, sans coordonnées, et la mise en page vit dans le dashboard.

Limite connue : renommer un élément (une table, par exemple) fait perdre sa position, car la clé change.

## Contraintes (`CHECK`)

- `source = github` ⇒ `github_repo`, `github_path` et `github_branch` sont remplis.
- `source = database` ⇒ `raw_content` est rempli.

## Source GitHub

1. Lecture : si `github_active_pr` est rempli **et** que la PR est ouverte, on lit le fichier sur la **branche de la PR**. Sinon on le lit sur `github_branch`.
2. Modification :
   - **pas de PR ouverte** : un bouton crée une branche et une **PR** vers `github_branch` avec le diagramme modifié, puis son numéro est enregistré dans `github_active_pr` ;
   - **PR déjà ouverte** : la modification est ajoutée en **nouveau commit sur la branche de la PR**. Pas de nouvelle PR.
3. Quand la PR est fermée ou mergée, on revient à `github_branch`. La prochaine modification ouvrira une nouvelle PR.
4. Accès à GitHub : par une **GitHub App** (pressentie, à confirmer).

## Sauvegarde

- **Dernière version seulement**, sans historique.
- La sauvegarde est **explicite** (bouton « Save ») : une modification accidentelle n'est pas enregistrée.

## À définir

- Le format JSON exact du `freeform` et de `layout_metadata`.
- La confirmation du choix GitHub App, et ses permissions (`contents: write`, `pull_requests: write` sur les dépôts choisis).
- La convention de nommage des branches créées.

Voir la feature [diagram-editor.md](../features/diagram-editor.md).
