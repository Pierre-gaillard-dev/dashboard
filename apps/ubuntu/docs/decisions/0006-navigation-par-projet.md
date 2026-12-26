# 0006 — Navigation par projet

- Statut : Accepté. Précise la [décision 0001](0001-direction-artistique-verre-spatial.md) et change les routes de la [décision 0004](0004-navigation-par-actions-preferences-gsettings.md).

## Contexte

La première coque avait une entrée Tickets, une liste de projets et une section Outils (Diagrammes, Contenu portfolio) dans la barre latérale. La version mobile, elle, part de la liste des projets : on ouvre un projet, puis on voit ses tickets. Les deux apps se contredisaient.

Le tableau Kanban en colonnes a aussi été revu : sur un écran large, deux colonnes séparées laissent beaucoup de vide, et l'objectif est un écran très sobre. Plusieurs mises en page ont été comparées sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-projets) (artefact privé).

## Décision

- **Une seule entrée « Projets »** dans la barre latérale. Tickets, Diagrammes et Contenu portfolio n'ont plus d'entrée propre : ils se trouvent dans le projet.
- **Trois onglets dans un projet** : Infos en premier, puis Tickets et Diagrammes. Ils sont soulignés et placés sur la ligne du titre.
- **Tickets en « liste et détail »** : la liste à gauche, le ticket choisi à droite. Seuls les tickets En cours et À faire y figurent.
- **La feature de chaque ticket est visible** sous son titre : un point de couleur et son nom.
- **Les tickets terminés et archivés s'ouvrent dans une modale.**

Écarté : les colonnes séparées, le détail dans une modale, un onglet séparé pour les tickets terminés, et un sélecteur d'onglets gris segmenté.

## Conséquences

- La barre latérale et les routes suivent cette décision. L'ancienne page Tickets, un tableau en colonnes, est retirée ; les écrans d'un projet restent à coder.
- Il n'y a plus de vue qui réunit les tickets de tous les projets.
- Un diagramme sans projet, possible dans le modèle de données, n'a plus d'endroit où s'afficher. À trancher.

Le détail des écrans est dans [projets-et-tickets.md](../projets-et-tickets.md).
