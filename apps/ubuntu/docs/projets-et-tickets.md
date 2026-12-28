# Projets et tickets

Les écrans d'un projet dans l'app desktop, selon la [décision 0006](decisions/0006-navigation-par-projet.md). Les règles métier des tickets sont dans [kanban.md](../../../docs/features/kanban.md), les couleurs et composants dans [design-system.md](design-system.md).

> Les images de cette page sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-projets) (artefact privé). Ce qui est codé, et ce qui s'en écarte, est dans [Dans le code](#dans-le-code).

| Écran              | Maquette                     | Code                                 |
| ------------------ | ---------------------------- | ------------------------------------ |
| Onglet Tickets     | Validée                      | Branché sur l'API                    |
| Terminés, archivés | Validée                      | Branché sur l'API                    |
| Onglet Infos       | Première version, à comparer | Présentation modifiable, le reste lu |
| Onglet Diagrammes  | Première version, à comparer | État vide : l'API n'a pas de routes  |
| Liste des projets  | Première version, à comparer | Lecture seule                        |

## Navigation

1. La barre latérale a une entrée « Projets », qui ouvre la liste des projets.
2. Choisir un projet ouvre ses onglets : **Infos**, **Tickets**, **Diagrammes**.
3. Le fil d'Ariane (« Projets / nom du projet ») revient à la liste, et son menu passe directement à un autre projet.

Les onglets sont sur la ligne du titre, à droite du nom du projet. Le bouton primaire de l'en-tête suit l'onglet : « + Ticket », ou « + Diagramme » dans Diagrammes.

## Onglet Tickets

![Onglet Tickets en thème clair : liste En cours puis À faire à gauche, avec la feature sous chaque titre, et détail du ticket choisi à droite](images/ecran-tickets-clair.png)

_Thème clair._

![Le même écran en nuit spatiale, avec les sous-tickets du premier ticket dépliés dans la liste](images/ecran-tickets-nuit.png)

_Nuit spatiale, sous-tickets dépliés._

### Liste

- Deux sections : **En cours**, puis **À faire**, chacune avec son compteur et un bouton « + ».
- Une ligne montre le rond à cocher, le titre et, dessous, la **feature** : un point de sa couleur et son nom. Un ticket sans feature n'a pas de deuxième ligne.
- À droite, seulement si besoin : un drapeau pour la priorité urgente et l'avancement des sous-tickets (« 2/3 »), dont la flèche les déplie sur place.
- Cocher le rond termine le ticket. Un toast permet d'annuler.
- Glisser un ticket le déplace. Une zone « Déposer ici pour terminer » apparaît pendant le geste.

Pendant un glisser, la liste montre ce que le dépôt fera :

| Geste                                         | Ce qui est montré                                  | Effet du dépôt                                                                                               |
| --------------------------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Survoler la moitié haute ou basse d'une carte | Un trait au-dessus ou en dessous                   | Le ticket prend cette place, dans cette section                                                              |
| Tenir le ticket immobile sur une carte        | La carte se remplit et s'entoure                   | Le ticket devient le dernier sous-ticket de la carte                                                         |
| Survoler les sous-tickets d'une carte dépliée | Le même trait, en retrait, entre deux sous-tickets | Le ticket devient un sous-ticket de la carte, à cette place. S'il l'était déjà, il change seulement de place |
| Glisser un sous-ticket vers une section       | Le même trait                                      | Il quitte son parent et revient au premier niveau                                                            |

Entrer dans une carte ou en sortir s'annule depuis le toast.

Les « features » sont les labels du projet ([données](../../../docs/database/tickets.md)).

### Détail

- Titre, boutons « Archiver » et « Terminer ».
- Statut, priorité, feature et date de début, puis la description et les sous-tickets.
- Le ticket choisi garde son fond de sélection dans la liste.
- Un **sous-ticket est un ticket** : le rond le coche, son titre l'ouvre dans le détail, où il se modifie, s'archive et reçoit ses propres sous-tickets. Le nom de son parent, au-dessus du titre, y ramène. Dans la liste, sa carte se déplie et sa ligne est marquée.
- Le menu « ⋯ » supprime le ticket et ses sous-tickets, après confirmation. Rien ne défait une suppression.

Un ticket se modifie **sur place**, là où chaque valeur est affichée (proposition U1 du canevas, retenue contre un mode édition et une modale) :

| Valeur            | Geste                                                                                          |
| ----------------- | ---------------------------------------------------------------------------------------------- |
| Titre             | Un clic le remplace par un champ. Entrée valide, Échap annule                                  |
| Description       | Un clic la remplace par une zone de texte. « Enregistrer » ou Ctrl Entrée valide, Échap annule |
| Priorité, feature | Un menu sous la valeur, avec une coche sur la valeur du ticket. « Aucune » retire la feature   |
| Statut            | Un clic passe de « À faire » à « En cours », ou l'inverse                                      |

## Onglet Infos

Première version, à comparer. La **présentation** du projet se modifie sur place, avec le geste de la description d'un ticket : un clic la remplace par une zone de texte, « Enregistrer » ou Ctrl Entrée valide, Échap annule. Elle s'écrit dans la langue de l'onglet choisi (FR, EN). Le reste de la fiche est en lecture seule.

## Terminés et archivés

![Modale « Terminés et archivés » au-dessus de l'onglet Tickets : onglets Terminés et Archivés, recherche, tickets groupés par mois](images/ecran-tickets-termines.png)

_Modale ouverte depuis le bouton « Terminés »._

- Le bouton « Terminés », avec son compteur, est à droite des onglets.
- La modale a deux onglets, Terminés et Archivés, et une recherche. Les tickets sont groupés par mois.
- Un ticket terminé peut être remis en cours ou archivé, un ticket archivé peut être restauré.

## Gabarits

| Élément                     | Valeur                                                                |
| --------------------------- | --------------------------------------------------------------------- |
| Liste                       | 384 px, réduite jusqu'à 250 px quand la fenêtre rétrécit              |
| Détail                      | Le reste de la largeur, 340 px au moins                               |
| Écart entre liste et détail | `space-20`                                                            |
| Largeur de fenêtre vérifiée | 960 px. « Terminés » passe alors sous le titre                        |
| Nom de projet long          | Les onglets passent sous le titre s'ils ne tiennent plus sur sa ligne |

## Dans le code

| Dossier ou fichier          | Rôle                                                                                     |
| --------------------------- | ---------------------------------------------------------------------------------------- |
| `services/projects.rs`      | `Projects` : la liste des projets et leurs compteurs, la fiche d'un projet               |
| `services/board.rs`         | `Board` : les tickets du projet ouvert, rangés par section, et les actions sur un ticket |
| `models/`                   | `Project`, `Ticket` : ce que les widgets affichent, sans type de l'API                   |
| `pages/projects/`           | La liste des projets                                                                     |
| `pages/project/`            | La page d'un projet : titre, onglets, bouton « Terminés »                                |
| `pages/project/tickets/`    | L'onglet Tickets : liste, détail modifiable sur place, glisser-déposer, toast            |
| `pages/project/ticket_row/` | Une ligne de la liste, et la ligne d'un sous-ticket                                      |
| `pages/project/history/`    | La fenêtre « Terminés et archivés »                                                      |
| `pages/project/infos/`      | L'onglet Infos                                                                           |
| `ui/split.rs`               | Le partage de la largeur entre liste et détail ([gabarits](#gabarits))                   |
| `shell/header/`             | Le fil d'Ariane et le menu qui passe d'un projet à l'autre                               |

**Chargement.** Les projets sont lus à l'ouverture de la session, puis à chaque affichage de la liste. Les tickets sont lus à l'ouverture d'un projet. Il n'y a pas encore de rafraîchissement en arrière-plan.

**Actions.** Une action appelle l'API, puis relit les tickets du projet : l'écran ne change qu'une fois l'action acceptée. Si l'appel échoue, rien ne change et un toast dit que l'action n'a pas abouti. « Annuler » défait la dernière action terminée, archivée, rangée dans une carte ou sortie d'une carte, pendant les six secondes du toast. Une capture montre un dépôt sans geste avec l'action de développement `tickets.show-landing::before:<id>`, `end:doing`, `inside:<id>` ou `under:<id>` (devant ce sous-ticket, dans sa carte dépliée).

**Sections.** L'API a des statuts, l'app des sections : « En cours » et « À faire » montrent les tickets des statuts de ces catégories, « Terminés » ceux de la catégorie terminée. Un ticket archivé n'apparaît que dans la fenêtre « Terminés et archivés ».

Ce que le code fait autrement que les maquettes, ou ne fait pas encore :

- **Couleur d'un projet** : elle n'est pas dans le contrat. L'app la déduit du rang du projet dans la liste (bleu, cuivre, sarcelle).
- **Nouveau ticket** : le bouton « + » ouvre un champ de titre dans la section. Entrée crée le ticket, Échap ou un champ vide annule. Il en va de même pour un sous-ticket.
- **Titre quitté sans valider** : le champ se referme si le titre n'a pas changé, et reste ouvert sinon. Rien n'est perdu ni enregistré en silence. Changer de ticket abandonne une modification en cours.
- **Feature d'un ticket à plusieurs étiquettes** : le menu remplace l'étiquette affichée et garde les autres.
- **Menus** : un menu GTK a sa propre surface et ne peut pas flouter la fenêtre derrière lui. Les menus (priorité, feature, changement de projet) posent donc le verre sur un fond opaque, au lieu du verre limpide du [design system](design-system.md).
- **Description** : affichée et saisie en texte brut, le Markdown n'est pas rendu.
- **Sous-tickets** : la liste et le détail montrent un niveau à la fois. Un sous-ticket qui a les siens affiche leur avancement (« 1/2 »), et les montre une fois ouvert.
- **Ordre des sous-tickets** : celui des tickets d'une section, la colonne du statut puis la place. Un sous-ticket coché descend donc sous ceux qui restent. L'API tient une place par parent et par statut : un ticket déposé parmi des sous-tickets garde son statut et ne quitte pas son groupe, et le trait se pose là où il arrivera vraiment.
- **Trait entre les sous-tickets** : dès que le pointeur a passé la moitié de l'en-tête d'une carte dépliée. Au-dessus, le trait reste devant la carte.
- **Tenir une carte sur une autre** : 0,6 seconde sans bouger de plus de 8 pixels. Bouger revient au trait d'insertion. Seules les cartes du premier niveau reçoivent un ticket par ce geste.
- **Sous-ticket archivé** : il quitte son parent et apparaît dans « Archivés », d'où il se restaure sous son parent.
- **Suppression** : dans le menu « ⋯ » du détail, à côté d'« Archiver ». La confirmation est la boîte de dialogue de libadwaita, sans habillage de l'app.
- **Modification refusée** : le titre ou la description reste dans son champ, ouvert, en plus du toast.
- **Date d'un ticket archivé** : celle de sa dernière modification, l'API ne date pas l'archivage.
- **Infos** : seule la présentation se modifie. « Visible en ligne », les liens, les technologies, la période, le contenu de la page et le nom du projet sont en lecture seule : leur modification n'est pas dessinée.
- **Présentation d'un projet** : c'est la description de sa page de portfolio (`metaDescription`), 500 caractères au plus. La saisie s'arrête à cette longueur. Si l'enregistrement échoue, la zone de texte reste ouverte avec ce qui a été saisi et le dit sous elle. Changer de langue ou de projet abandonne la saisie en cours.
- **Bouton primaire de l'en-tête** : actif dans l'onglet Tickets seulement, « + Projet » et « + Diagramme » sont inactifs.

Captures avec les données de démonstration de l'API ([development.md](../../api/docs/development.md)) : voir les variables de développement du [README](../README.md#lancer-lapp).

## À définir

- **Infos, Diagrammes et liste des projets** : comparer plusieurs propositions.
- **Modifier la fiche d'un projet** : « Visible en ligne », liens, technologies, période, contenu de la page, nom du projet. Les liens s'ouvrent déjà au clic, les dates et les technologies demandent un sélecteur.
- **Texte modifiable sur place** : rien ne le signale avant le survol.
- **Menus en verre** : garder le fond opaque, ou dessiner les menus dans la fenêtre pour retrouver le flou.
- **Gérer les features** : en créer, en renommer, en supprimer. Le menu ne fait qu'en choisir une.
- **Glisser plus profond** : le glisser ne dépose pas dans un sous-ticket, ni dans la liste des sous-tickets du détail.
- **Suppression et confirmation** : place du bouton, habillage de la boîte de dialogue.
- **Description en Markdown** : rendu, et aide à la saisie.
- **Rafraîchissement** : quand relire les tickets d'un projet resté ouvert.
- **Onglet ouvert par défaut** : les maquettes ouvrent un projet sur Tickets.
- **Ticket avec plusieurs labels** : la ligne n'en montre qu'un.
- **Diagramme sans projet** : rendre le projet obligatoire, ou lui trouver une place.
- **Raccourcis clavier** : « G puis T » visait l'ancienne page Tickets.
