# Recherche Ctrl K

Une fenêtre pour retrouver un ticket, un projet ou un diagramme, et lancer une action, depuis n'importe quelle page. Les couleurs et composants sont dans [design-system.md](design-system.md), les écrans d'un projet dans [projets-et-tickets.md](projets-et-tickets.md).

> Les images sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-recherche) (artefact privé). La palette n'est pas encore codée : la barre de recherche de l'en-tête est inactive.

![Fenêtre de recherche en thème clair, avant la saisie : à gauche les tickets, projets et diagrammes ouverts récemment puis les actions, à droite l'aperçu du ticket choisi](images/ecran-recherche-clair.png)

_Avant la saisie._

![La même fenêtre avec « diag » saisi : résultats groupés en Tickets, Projets, Diagrammes et Actions, et l'aperçu du premier ticket](images/ecran-palette.png)

_Saisie en cours._

La liste est à gauche, l'**aperçu** du résultat choisi à droite (proposition CK3 du canevas, retenue contre des groupes sans aperçu, une liste unique, des onglets et une liste sous le champ de l'en-tête).

- **Ouvrir** : Ctrl K, ou un clic sur la barre de recherche de l'en-tête. Le champ a le focus.
- **Clavier** : ↑ et ↓ changent de résultat et passent d'un bout à l'autre, Entrée l'ouvre, Échap ferme. Le focus reste dans le champ.
- **Souris** : le survol choisit un résultat, un clic l'ouvre. Un clic dehors ferme.
- **Taille** : la fenêtre ne change pas de hauteur d'un résultat à l'autre. La liste défile.

## Avant la saisie

« Ouverts récemment » : les cinq derniers tickets, projets et diagrammes ouverts, sur cet ordinateur. Puis « Actions » (proposition CV1 du canevas, retenue contre les tickets en cours et un champ seul).

## Résultats

| Groupe     | Cherché dans                                                                           | Entrée                                                                                                                                                 |
| ---------- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Tickets    | Le titre et la feature, tous projets confondus. Sous-tickets, terminés, archivés aussi | Ouvert : le détail. Terminé : la [frise](projets-et-tickets.md#ouvrir-un-ticket-terminé). Archivé : la fenêtre « Terminés et archivés », sur son titre |
| Projets    | Le nom, projets terminés compris                                                       | Le projet, sur Tickets, ou sur Infos s'il est terminé                                                                                                  |
| Diagrammes | Le nom, et le mot « diagramme »                                                        | L'onglet Diagrammes, sur ce diagramme                                                                                                                  |
| Actions    | Le nom de l'action                                                                     | L'action                                                                                                                                               |

- **Saisie** : les accents, les majuscules et les apostrophes ne comptent pas. Chaque mot doit se trouver dans le résultat. La partie trouvée du titre est en gras violet.
- **Ordre d'un groupe** : d'abord ce qui commence par la saisie, puis un mot qui commence par elle, puis le reste. Un ticket en cours passe avant un ticket à faire, puis viennent les sous-tickets, les terminés et les archivés.
- **Ordre des groupes** : celui qui a le meilleur résultat est en premier. « portfolio » montre le projet avant les vieux tickets qui le citent.
- **Beaucoup de tickets** : quatre, puis « Voir les 12 tickets », qui les déplie sur place.
- **Projet supprimé** : ni lui ni ses tickets n'apparaissent.
- **Tickets pas encore lus** : trois lignes grises, en dernier. Si le serveur ne répond pas, « Tickets non lus, serveur injoignable » et un bouton pour réessayer ([chargement-et-erreurs.md](chargement-et-erreurs.md)).

### Aucun résultat

![Fenêtre réduite à deux lignes : « Aucun résultat pour « sauvegarde nas » », puis « Créer le ticket « sauvegarde nas » dans Dashboard Overkill »](images/ecran-recherche-aucun-clair.png)

Dans un projet, Entrée crée un ticket « À faire » avec le texte saisi. Un toast permet d'annuler. Ailleurs, le message est seul. Il n'y a pas d'aperçu.

## Aperçu

![Aperçu d'un projet en thème clair : planète, compteurs, présentation, technologies et tickets en cours](images/ecran-recherche-projet-clair.png)

_Un projet._

![Aperçu d'un diagramme en nuit spatiale : le dessin du schéma de la base sous son nom](images/ecran-recherche-diagramme-nuit.png)

_Un diagramme, nuit spatiale._

![Aperçu de l'action « Aller à l'accueil » : son raccourci et les tickets en cours](images/ecran-recherche-action-clair.png)

_Une action._

| Résultat                | Aperçu                                                                                                 |
| ----------------------- | ------------------------------------------------------------------------------------------------------ |
| Ticket                  | Projet, statut, feature, date de début, description, sous-tickets                                      |
| Ticket terminé          | Le même, avec ses dates de début et de fin                                                             |
| Sous-ticket             | Projet, statut, feature, puis les sous-tickets de son parent, lui en gras                              |
| Projet                  | Planète, nombre de tickets en cours, à faire et terminés, présentation, technologies, tickets en cours |
| Diagramme               | Projet, type, et son dessin                                                                            |
| Nouveau ticket          | Projet, raccourci, et les tickets déjà à faire, pour voir un doublon                                   |
| Nouveau projet          | Ce que la fenêtre demande                                                                              |
| Nouveau diagramme       | Projet, et les diagrammes qu'il a déjà                                                                 |
| Aller à l'accueil       | Raccourci, et les tickets en cours de tous les projets                                                 |
| Aller aux projets       | Raccourci, et les projets en cours                                                                     |
| Passer en nuit spatiale | Une vignette de l'app dans l'autre thème. En nuit, l'action devient « Passer au thème clair »          |
| Voir les 12 tickets     | Les tickets qui ne sont pas encore affichés                                                            |

L'aperçu se lit seulement : rien ne s'y modifie. « Nouveau ticket » et « Nouveau diagramme » n'apparaissent que dans un projet en cours.

## Gabarits

| Élément       | Valeur                                                                                           |
| ------------- | ------------------------------------------------------------------------------------------------ |
| Fenêtre       | 900 × 590 px, à 96 px du haut                                                                    |
| Liste         | 372 px, le reste pour l'aperçu                                                                   |
| Champ         | 58 px de haut, texte `palette-input`                                                             |
| Ligne         | 40 px, rayon `radius-item`, fond `accent-selected` pour le résultat choisi                       |
| Dessin, thème | Vignette de 210 px de haut                                                                       |
| Verre         | `glass-form-*`, comme les fenêtres de saisie : la palette passe devant les planètes de l'accueil |

## À définir

- **Lire tous les tickets** : l'API donne les tickets projet par projet, sans recherche. Les lire tous à l'ouverture suffit pour quelques projets, sinon il faut une route de recherche.
- **Diagrammes** : l'API n'a pas encore de routes ([diagrams.md](../../../docs/database/diagrams.md#à-définir)). Le groupe reste absent d'ici là.
- **Ouverts récemment** : où garder la liste, et l'effacer à la déconnexion.
- **Raccourcis G puis A, G puis P** : proposés dans la maquette, à confirmer. Ils ne doivent pas partir pendant une saisie.
- **Chercher dans les descriptions** : seuls les titres et les features sont lus.
- **Petite fenêtre** : sous 960 px de large, dire si l'aperçu disparaît.

## Dans le code

La recherche est codée ([shell/palette/](../src/shell/palette/)) et suit cette maquette, sauf le groupe Diagrammes et « Nouveau diagramme », qui attendent les routes de l'API. Ce qui précise ou s'écarte :

| Fichier               | Rôle                                                                              |
| --------------------- | --------------------------------------------------------------------------------- |
| `search.rs`           | La recherche, sans widget : saisie, rang, groupes, lignes et aperçu d'un résultat |
| `recent.rs`           | « Ouverts récemment » : la liste des dernières ouvertures et sa préférence        |
| `imp.rs`, `palette.*` | La fenêtre : champ, liste, aperçu, clavier et souris                              |
| `mod.rs`              | `Command` : ce que le résultat choisi demande à la fenêtre de l'app               |

**Ouverture.** `win.open-palette` ouvre la recherche, ou la ferme si elle est ouverte. Elle ne s'ouvre pas au-dessus d'une autre fenêtre de l'app, ni avant la connexion. À la fermeture, le focus revient où il était.

**Lecture.** La recherche lit ce que l'[accueil](accueil.md#dans-le-code) lit déjà : les tickets de tous les projets, relus à chaque retour sur l'accueil et à chaque retour du serveur. C'est le choix d'attente pour « Lire tous les tickets ». Un projet dont les tickets sont lus est cherché, même si ceux d'un autre manquent : la ligne « Tickets non lus, serveur injoignable » s'ajoute alors sous les résultats. « Réessayer » relit tous les projets.

**Ordre.** Les rangs sont ceux de la maquette : à rang égal, un projet passe devant un ticket à faire, et derrière un ticket en cours. Plus de cinq tickets trouvés : quatre, puis « Voir les N tickets ». Une autre saisie les replie.

**Ouvrir un ticket.**

- En cours ou à faire : son détail. Un sous-ticket s'ouvre lui-même, quel que soit son état, tant que son ticket n'est ni terminé ni archivé.
- Terminé : la frise, à la période qui contient sa fin, le ticket ouvert dans son [panneau](projets-et-tickets.md#ouvrir-un-ticket-terminé). Pour un sous-ticket, son ticket y est déplié ; s'il n'est pas coché, c'est son ticket que le panneau ouvre. Sans date de fin, c'est la fenêtre « Terminés et archivés », sur son titre.
- Archivé : la fenêtre « Terminés et archivés », onglet Archivés, sur le titre du ticket ou, pour un sous-ticket, de celui qui le porte.

**Créer un ticket.** « Créer le ticket » n'est proposé que dans un projet en cours. Le ticket s'ouvre dans le détail ; le toast « Ticket créé » le supprime avec « Annuler ».

**Ouverts récemment.** La préférence `recently-opened` garde les douze dernières ouvertures, sur cet ordinateur ; les cinq premières qui existent encore sont montrées. Y entre un ticket ouvert dans le détail, dans le panneau de la frise ou depuis l'accueil, un projet affiché, et ce que la recherche ouvre. La déconnexion vide la liste. C'est le choix d'attente pour « Ouverts récemment ».

**Aperçu.**

- La description d'un ticket se lit en [Markdown](projets-et-tickets.md#description-dun-ticket), comme dans son détail.
- Un sous-ticket montre sa propre feature, pas celle du ticket qui le porte.
- « Nouveau ticket » liste au plus six tickets à faire.
- Seul « N » est écrit en raccourci : « G puis A » et « G puis P » ne sont ni codés ni affichés tant qu'ils ne sont pas confirmés.
- La touche d'un raccourci reprend celle du [design system](design-system.md), plus haute que celle de la maquette.

**Petite fenêtre.** La recherche reste à 96 px du haut et garde l'aperçu. Elle perd en hauteur pour laisser 24 px sous elle, et en largeur pour tenir dans la fenêtre. C'est le choix d'attente pour « Petite fenêtre ».

**Outils de développement.** `OVERKILL_ACTIVATE=win.search::diag` ouvre la recherche sur un texte, et `palette.move::2` y descend de deux résultats.
