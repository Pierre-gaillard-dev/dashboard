# Domaine `tickets` — Tickets & Kanban

## Tables

| Table               | Rôle                                                                  |
| ------------------- | --------------------------------------------------------------------- |
| `ticket`            | Un ticket                                                             |
| `status`            | Statuts **globaux** = colonnes du Kanban, communes à tous les projets |
| `label`             | Étiquettes **propres à un projet**                                    |
| `ticket_label`      | Liaison N-N ticket ↔ label                                            |
| `ticket_attachment` | Pièces jointes d'un ticket                                            |

## `ticket`

| Champ                    | Rôle                                                                                                          |
| ------------------------ | ------------------------------------------------------------------------------------------------------------- |
| `name`, `body`           | Titre et description (Markdown)                                                                               |
| `priority`               | `low`, `medium`, `high`, `urgent` (nullable = sans priorité)                                                  |
| `position`               | Ordre dans la colonne (premier niveau) ou parmi les enfants du parent (sous-ticket). Sert au glisser-déposer. |
| `start_date`, `end_date` | **Remplies automatiquement** au changement de statut (voir plus bas)                                          |
| `is_archived`            | Archivage **manuel**                                                                                          |
| `project_id`             | Projet (obligatoire : un projet = un tableau)                                                                 |
| `parent_id`              | Ticket parent (voir Hiérarchie)                                                                               |
| `status_id`              | Colonne courante                                                                                              |

### Dates automatiques

Chaque `status` a une `category` (`todo`, `in_progress`, `done`). Quand un ticket change de statut :

| Passage vers                          | Effet                                 |
| ------------------------------------- | ------------------------------------- |
| `in_progress`                         | `start_date = now()` si elle est vide |
| `done`                                | `end_date = now()`                    |
| `todo` ou `in_progress` depuis `done` | `end_date` remise à `null`            |

### Hiérarchie (`parent_id`)

**Profondeur illimitée** : un sous-ticket peut avoir ses propres sous-tickets.

| `parent_id` | Le ticket est…                  | Affichage                                                                                                    |
| ----------- | ------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| `null`      | un ticket de **premier niveau** | **Carte** du tableau, dans la colonne de son statut                                                          |
| renseigné   | un **sous-ticket**              | Dans la carte de son parent, replié par défaut, déroulable avec une flèche. Terminé (statut `done`) = coché. |

Il n'y a pas de type de ticket particulier : une **montée de version** est un ticket classique (ex. « v1.2 ») dont les tickets de la version sont les enfants.

L'API doit empêcher les cycles : un ticket ne peut pas devenir le descendant de lui-même. Les requêtes sur l'arborescence utilisent un `WITH RECURSIVE`.

## `status`

`slug`, `name`, `category`, `position` (ordre des colonnes) et `color`. Statuts globaux pour l'instant.

## `label`

Propre à un projet (`project_id`), avec un `slug` unique par projet et une `color`. L'API vérifie qu'un label n'est posé que sur un ticket du même projet.

## `ticket_attachment`

Métadonnées du fichier (`file_name`, `mime_type`, `size_bytes`) et `storage_key`. Le binaire n'est pas en base : il est stocké **sur le disque local** du serveur, dans un dossier configuré (`ATTACHMENTS_DIR`), et `storage_key` est son chemin relatif dans ce dossier. En déploiement conteneurisé, ce dossier doit être un **volume persistant** inclus dans les sauvegardes.

## À définir

- La taille maximale et les types de fichiers autorisés pour les pièces jointes.
- La stratégie de réordonnancement de `position` : renumérotation, ou écarts entre valeurs.

Voir la feature [kanban.md](../features/kanban.md).
