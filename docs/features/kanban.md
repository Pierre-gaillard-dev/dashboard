# Kanban / gestion de tickets

## Objectif

Un gestionnaire de tâches de type Trello, au cœur du dashboard, utilisé au quotidien depuis les apps natives.

## Comportement

### Tableaux et colonnes

- **Un projet = un tableau.** Chaque ticket appartient à un projet. Pas de tickets hors projet pour l'instant.
- **Colonnes = statuts globaux**, communs à tous les projets, ordonnés par `position` et colorés. Chaque statut a une catégorie (`todo`, `in_progress`, `done`).

### Tickets

- Titre, description en **Markdown**, **priorité** (low → urgent), **labels** du projet (colorés), **pièces jointes**.
- **Glisser-déposer** des cartes dans une colonne et entre colonnes (`position`, changement de statut).
- **Dates automatiques** :
  - date de début au premier passage dans un statut `in_progress` ;
  - date de fin au passage dans un statut `done` ;
  - la date de fin est remise à vide si le ticket revient en arrière.

### Pièces jointes

- Un ticket porte des fichiers de **tout type**, de **20 Mo au plus** chacun (`ATTACHMENT_MAX_BYTES`).
- Un fichier **retiré** disparaît du ticket mais reste récupérable **24 heures** : c'est ce qui permet d'annuler un retrait. Passé ce délai, l'API l'efface.
- Supprimer un ticket efface ses fichiers, sans délai pour les récupérer.
- Détail des routes et du stockage : [database/tickets.md](../database/tickets.md#ticket_attachment).

### Cartes et sous-tickets (checklist)

- **Seuls les tickets de premier niveau** (sans `parent_id`) sont des cartes du tableau.
- Un ticket peut avoir des sous-tickets (`parent_id`), **sans limite de profondeur**.
- Ils s'affichent **dans la carte du parent**, **repliés par défaut**, et se déroulent avec une petite flèche.
- Ils servent de **checklist** : un sous-ticket terminé = un élément coché.

### Montées de version

- Une version est un **ticket classique** (ex. « v1.2 ») : les tickets qui la composent sont ses **sous-tickets**.
- Aucun type de ticket particulier.

### Archivage

- **Manuel uniquement** pour l'instant : un ticket archivé disparaît du tableau mais reste en base.

## Hors périmètre (pour l'instant)

Commentaires, historique des changements, temps estimé, statuts par projet, tickets hors projet, archivage automatique.

## Apps concernées

- `apps/api` : CRUD, réordonnancement, dates automatiques, pièces jointes, archivage.
- `apps/ubuntu`, `apps/kotlin` : interfaces principales. Sur Ubuntu, les tickets s'affichent en liste avec leur détail, et seuls ceux à faire et en cours sont visibles ([écrans](../../apps/ubuntu/docs/projets-et-tickets.md)).

## Données

[database/tickets.md](../database/tickets.md)

## À définir

- L'affichage d'une version : barre de progression, liste des tickets rattachés…
- Le fonctionnement hors ligne et la synchronisation sur les apps natives.
