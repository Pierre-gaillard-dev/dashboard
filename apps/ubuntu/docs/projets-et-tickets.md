# Projets et tickets

Les écrans d'un projet dans l'app desktop, selon la [décision 0006](decisions/0006-navigation-par-projet.md). Les règles métier des tickets sont dans [kanban.md](../../../docs/features/kanban.md), les couleurs et composants dans [design-system.md](design-system.md).

> Ce sont des maquettes : la barre latérale suit cette navigation, les écrans d'un projet restent à coder. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-projets) (artefact privé).

| Écran              | État                         |
| ------------------ | ---------------------------- |
| Onglet Tickets     | Validé                       |
| Terminés, archivés | Validé                       |
| Onglet Infos       | Première version, à comparer |
| Onglet Diagrammes  | Première version, à comparer |
| Liste des projets  | Première version, à comparer |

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

## À définir

- **Infos, Diagrammes et liste des projets** : comparer plusieurs propositions.
- **Onglet ouvert par défaut** : les maquettes ouvrent un projet sur Tickets.
- **Ticket avec plusieurs labels** : la ligne n'en montre qu'un.
- **Diagramme sans projet** : rendre le projet obligatoire, ou lui trouver une place.
- **Raccourcis clavier** : « G puis T » visait l'ancienne page Tickets.
