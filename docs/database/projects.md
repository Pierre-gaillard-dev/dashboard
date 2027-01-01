# Domaine `projects` — Projets & Portfolio

Ce domaine gère les projets (utilisés par le Kanban et le portfolio) et leur contenu multilingue.

## Tables

| Table             | Rôle                                                                          |
| ----------------- | ----------------------------------------------------------------------------- |
| `project`         | Un projet : couleur, URLs, visibilité, ordre, dates                           |
| `tx_project`      | Traductions : `slug`, `title`, `meta_title`, `meta_description`               |
| `project_bloc`    | Bloc de contenu (`text`, `carousel`, `demo`, `video`), ordonné par `position` |
| `tx_project_bloc` | Traductions d'un bloc : `title`, `content`                                    |
| `stack`           | Technologie (`title`, `slug`, `color`)                                        |
| `project_stack`   | Liaison N-N projet ↔ stack                                                    |

## Règles métier

### Création d'un projet

- On saisit un **nom**, qui remplit `title` (et le `slug` généré) des traductions **`fr` et `en`**.
- `project` n'a donc pas de nom propre : le nom affiché est le `title` dans la langue courante, ou en `fr` par défaut.
- La traduction dans la **langue par défaut** (`fr`) ne peut pas être supprimée ; les autres oui.

### Couleur

- `color` : un nom parmi sept (`blue`, `copper`, `teal`, `pink`, `purple`, `olive`, `grey`), enum `project_color`. La liste est celle du contrat (`PROJECT_COLORS`).
- C'est un nom, pas un code couleur : chaque client dessine la palette de ce nom, dans ses thèmes.
- Elle se choisit à la création (`blue` par défaut) et se change ensuite. Deux projets peuvent avoir la même.

### Suppression

- Supprimer un projet (`DELETE /v1/projects/{id}`) ne l'efface pas : `deleted_at` reçoit la date. Il part avec ses tickets, ses labels et ses blocs, quel que soit leur nombre.
- Un projet supprimé **n'existe plus** pour le reste de l'API : listes, lecture, modification, tickets et labels du projet (404), portfolio. Seule `GET /v1/projects/deleted` le montre, avec sa date d'effacement (`purgeAt`).
- Il sort de l'ordre : les autres projets sont renumérotés. Il garde son ancien `position`, pour y revenir.
- **Restaurer** (`POST /v1/projects/{id}/restore`) vide `deleted_at`. Le projet revient à son rang d'avant (borné), avec ses tickets et sa visibilité.
- **Adresses** : ses `slug` restent réservés pendant le délai. Un projet créé avec le même nom reçoit un suffixe (`-2`).
- **Effacement** : au bout de **30 jours** (`PROJECT_RETENTION_DAYS`), l'API efface le projet, ses tickets et ses labels. Elle le fait au démarrage, puis toutes les six heures. Les diagrammes du projet restent, sans projet (`project_id` vidé).
- Les fichiers joints à ses tickets sont effacés du disque par le ménage des pièces jointes qui suit ([tickets.md](tickets.md#ticket_attachment)).

### Fin d'un projet

- Un projet est **terminé** quand son `end_date` est aujourd'hui ou passé. Il n'y a pas d'autre statut : vider la date le remet en cours.
- **Terminer** (`POST /v1/projects/{id}/finish`) pose la date de fin et, avec `archiveOpenTickets`, archive d'un coup les tickets **ouverts** : premier niveau, non archivés, à faire ou en cours. Leurs sous-tickets suivent leur parent, sans être archivés eux-mêmes. La réponse cite les tickets archivés par cet appel.
- **Défaire** (`POST /v1/projects/{id}/reopen`) remet la date de fin donnée et sort des archives les tickets cités. Un ticket d'un autre projet est ignoré.
- Chaque appel passe en entier ou pas du tout. Modifier `end_date` par `PATCH` reste possible : il ne touche pas aux tickets.

### Publication

- `is_public = false` par défaut : le projet existe dans le dashboard (Kanban, diagrammes) sans être visible dans le portfolio.
- Les `meta_title` / `meta_description` sont **nullable**. Une traduction est **complète** quand les deux sont remplies.
- Publier exige **au moins une traduction complète**. Un projet publié doit en garder une : l'API refuse de vider les meta (ou de supprimer) sa dernière traduction complète.
- Le portfolio n'affiche le projet que dans les langues où sa traduction est complète.

### Affichage dans le portfolio

- `position` : ordre d'affichage, de `0` à `n-1`. Il se change en déplaçant un projet (`POST /v1/projects/{id}/move`) : les autres sont renumérotés.
- `is_featured` : mise en avant.
- `start_date` / `end_date` : période du projet.

### Blocs

- Ordonnés par `position` (`0` à `n-1`), unique par projet. Création à une position, déplacement et suppression renumérotent les autres blocs.
- `text` : titre et contenu traduits. `demo` et `video` : en plus une `integration_url`, obligatoire.
- Un bloc a **au moins une traduction** ; les autres langues s'ajoutent ensuite. Pas d'exigence de traduction des blocs pour publier : un bloc non traduit dans une langue est omis de la page dans cette langue.
- Modifier un bloc ou une traduction met à jour le `updated_at` du projet.
- Le type **`carousel` n'est pas encore pris en charge** : la gestion des médias (upload, hébergement) sera conçue plus tard. En attendant, les médias (`cover_url`, `integration_url`) sont des URLs.

## Relations avec les autres domaines

- `ticket.project_id` et `label.project_id` : un tableau Kanban par projet ([tickets.md](tickets.md)).
- `diagram.project_id` : rattachement optionnel ([diagrams.md](diagrams.md)).

## Consommateurs

- Le portfolio Astro (lecture seule, projets publics) : voir [features/portfolio-api.md](../features/portfolio-api.md).
