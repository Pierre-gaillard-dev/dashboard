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
- Glisser un ticket change sa section. Une zone « Déposer ici pour terminer » apparaît pendant le geste.

Les « features » sont les labels du projet ([données](../../../docs/database/tickets.md)).

### Détail

- Titre, boutons « Archiver » et « Terminer ».
- Statut, priorité, feature et date de début, puis la description et les sous-tickets.
- Le ticket choisi garde son fond de sélection dans la liste.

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

**Actions.** Une action appelle l'API, puis relit les tickets du projet : l'écran ne change qu'une fois l'action acceptée. Si l'appel échoue, rien ne change et un toast dit que l'action n'a pas abouti. « Annuler » défait la dernière action terminée ou archivée, pendant les six secondes du toast.

**Sections.** L'API a des statuts, l'app des sections : « En cours » et « À faire » montrent les tickets des statuts de ces catégories, « Terminés » ceux de la catégorie terminée. Un ticket archivé n'apparaît que dans la fenêtre « Terminés et archivés ».

Ce que le code fait autrement que les maquettes, ou ne fait pas encore :

- **Couleur d'un projet** : elle n'est pas dans le contrat. L'app la déduit du rang du projet dans la liste (bleu, cuivre, sarcelle).
- **Nouveau ticket** : le bouton « + » ouvre un champ de titre dans la section. Entrée crée le ticket, Échap ou un champ vide annule. Il en va de même pour un sous-ticket.
- **Titre quitté sans valider** : le champ se referme si le titre n'a pas changé, et reste ouvert sinon. Rien n'est perdu ni enregistré en silence. Changer de ticket abandonne une modification en cours.
- **Feature d'un ticket à plusieurs étiquettes** : le menu remplace l'étiquette affichée et garde les autres.
- **Menus** : un menu GTK a sa propre surface et ne peut pas flouter la fenêtre derrière lui. Les menus (priorité, feature, changement de projet) posent donc le verre sur un fond opaque, au lieu du verre limpide du [design system](design-system.md).
- **Description** : affichée et saisie en texte brut, le Markdown n'est pas rendu.
- **Sous-tickets** : un seul niveau est affiché.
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
- **Description en Markdown** : rendu, et aide à la saisie.
- **Rafraîchissement** : quand relire les tickets d'un projet resté ouvert.
- **Onglet ouvert par défaut** : les maquettes ouvrent un projet sur Tickets.
- **Ticket avec plusieurs labels** : la ligne n'en montre qu'un.
- **Diagramme sans projet** : rendre le projet obligatoire, ou lui trouver une place.
- **Raccourcis clavier** : « G puis T » visait l'ancienne page Tickets.
