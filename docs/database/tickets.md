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

| Champ         | Rôle                                                                            |
| ------------- | ------------------------------------------------------------------------------- |
| `file_name`   | Nom donné par le client, sans dossier ni caractère de contrôle (255 caractères) |
| `mime_type`   | Type annoncé par le client, ou `application/octet-stream`                       |
| `size_bytes`  | Poids du fichier                                                                |
| `storage_key` | `<2 premiers caractères de l'id>/<id>` : jamais le nom du fichier               |
| `removed_at`  | Date du retrait. Vide : le fichier est sur son ticket                           |

### Règles

- **Envoi** (`POST /v1/tickets/{id}/attachments`, `multipart/form-data`, partie `file`) : un fichier par requête, de **tout type**. Au-delà de `ATTACHMENT_MAX_BYTES` (**20 Mo** par défaut) : `413 ATTACHMENT_TOO_LARGE`. Vide : `422 EMPTY_ATTACHMENT`. Le fichier est écrit sur le disque avant sa ligne.
- **Lecture** (`GET /v1/attachments/{id}/content`) : le fichier est toujours servi comme un **téléchargement** (`Content-Disposition: attachment`, `nosniff`), jamais comme une page. Un fichier HTML ou SVG joint ne s'exécute donc pas sur le domaine de l'API.
- **Retrait** (`DELETE /v1/attachments/{id}`) : `removed_at` reçoit la date. Le fichier sort des listes et ne se lit plus, mais il reste sur le disque.
- **Restauration** (`POST /v1/attachments/{id}/restore`) : possible pendant **24 heures** (`ATTACHMENT_RETENTION_HOURS`, dans le contrat). C'est ce qui permet aux apps d'annuler un retrait.
- **Ménage** : au démarrage, puis toutes les six heures, l'API efface les pièces jointes retirées depuis plus de 24 heures, puis les fichiers du disque qu'aucune ligne ne désigne plus (ticket supprimé, projet effacé, envoi interrompu). Un fichier de moins d'une heure est laissé : son envoi est peut-être en cours.
- Supprimer un ticket efface les lignes de ses pièces jointes (cascade). Il n'y a pas de délai pour les récupérer.

## À définir

- Des vignettes calculées par l'API pour les images jointes : les apps lisent aujourd'hui le fichier entier.
- La stratégie de réordonnancement de `position` : renumérotation, ou écarts entre valeurs.

Voir la feature [kanban.md](../features/kanban.md).
