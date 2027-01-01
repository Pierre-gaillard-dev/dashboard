# Projets et tickets

Les écrans d'un projet dans l'app desktop, selon la [décision 0006](decisions/0006-navigation-par-projet.md). Les règles métier des tickets sont dans [kanban.md](../../../docs/features/kanban.md), les couleurs et composants dans [design-system.md](design-system.md).

> Les images de cette page sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-projets) (artefact privé). Ce qui est codé, et ce qui s'en écarte, est dans [Dans le code](#dans-le-code).

| Écran               | Maquette | Code                                             |
| ------------------- | -------- | ------------------------------------------------ |
| Onglet Tickets      | Validée  | Branché sur l'API                                |
| Frise des terminés  | Validée  | Branchée sur l'API                               |
| Terminés, archivés  | Validée  | Branché sur l'API                                |
| Onglet Infos        | Validée  | Modifiable, features comprises                   |
| Onglet Diagrammes   | Validée  | État vide : l'éditeur sera une app web incrustée |
| Liste des projets   | Validée  | Codée                                            |
| Frise des projets   | Validée  | Codée                                            |
| Projets terminés    | Validée  | Codés                                            |
| Terminer un projet  | Validée  | Codé                                             |
| Couleur d'un projet | Validée  | Codée                                            |
| Supprimer un projet | Validée  | Codée                                            |
| Nouveau projet      | Validée  | Codé                                             |

## Navigation

1. La barre latérale a une entrée « Projets », qui ouvre la liste des projets.
2. Choisir un projet ouvre ses onglets : **Infos**, **Tickets**, **Diagrammes**.
3. Le fil d'Ariane (« Projets / nom du projet ») revient à la liste, et son menu passe directement à un autre projet.

Les onglets sont sur la ligne du titre, à droite du nom du projet. Le bouton primaire de l'en-tête suit l'onglet : « + Ticket », ou « + Diagramme » dans Diagrammes.

## Liste des projets

![Liste des projets en thème clair : une carte par projet, sur deux colonnes, avec sa planète, son nom, ses compteurs et ses tickets en cours ; à droite du titre, « Terminés 5 » et les deux vues](images/ecran-projets-clair.png)

_Thème clair._

![La même liste en nuit spatiale, pendant un glisser : la carte déplacée est estompée et un trait vertical montre où elle ira](images/ecran-projets-ordre-nuit.png)

_Nuit spatiale, changement d'ordre._

Une **carte par projet en cours**, sur deux colonnes (proposition I1 du canevas, retenue contre des lignes, des planètes sans carte, un tri par état et une liste avec aperçu).

- **Haut de la carte** : la planète du projet, ou son image principale s'il en a une.
- **Compteurs** : « 6 à faire · 2 en cours », à droite du nom. Un compteur à zéro ne s'affiche pas. Sans ticket actif, « Aucun ticket ».
- **Tickets en cours** : les deux premiers, avec la couleur de leur feature et l'avancement de leurs sous-tickets, puis « et 2 de plus en cours ». Sinon, « Rien en cours ».
- **Ouvrir** : un clic sur un ticket l'ouvre dans l'onglet Tickets de son projet. Un clic ailleurs sur la carte ouvre le projet.
- **Ordre** : glisser une carte la déplace. Elle s'estompe, et un trait vertical `focus-ring` montre où elle ira. La lâcher sur elle-même ou hors de la liste ne change rien. Le fil d'Ariane suit le même ordre. L'API le garde (`moveProject`).
- **Aucun projet** : voir [Créer un projet](#créer-un-projet).

À droite du titre, deux icônes passent des cartes à la [frise](#frise-des-projets). La vue choisie reste en place quand un projet s'ouvre puis se referme.

### Projets terminés

![Fenêtre « Projets terminés » en nuit spatiale : une ligne par projet, rangées par année, avec technologies, nombre de tickets et période](images/ecran-projets-termines-nuit.png)

_Nuit spatiale._

**Un projet est terminé quand sa date de fin est aujourd'hui ou passée.** Elle se règle dans la [période](#onglet-infos) de l'onglet Infos. Il n'y a pas d'autre statut : retirer la date de fin remet le projet en cours.

- **Où il disparaît** : des cartes, du menu du fil d'Ariane, et du système solaire, des chiffres « En cours » et « À faire » et des tickets en cours de l'[accueil](accueil.md). Ses tickets terminés comptent toujours dans la courbe.
- **Bouton « Terminés 5 »** : à droite du titre, dans les deux vues. Il ne s'affiche pas sans projet terminé.
- **Fenêtre** : une ligne par projet, le dernier terminé en premier, rangées par année de fin. Planète, nom, technologies, nombre de tickets terminés, période. Échap, la croix ou un clic dehors la ferme.
- **Ouvrir** : un clic ouvre le projet, sur son onglet Infos.

### Terminer un projet qui a encore des tickets

![Fenêtre « Terminer Dashboard Overkill ? » en nuit spatiale : 8 tickets encore ouverts, un choix entre les laisser ouverts et les archiver, puis Annuler et Terminer le projet](images/ecran-projet-terminer-nuit.png)

_Nuit spatiale._

Choisir une date de fin, aujourd'hui ou passée, ouvre une fenêtre si le projet a des tickets à faire ou en cours (proposition TP1 du canevas, retenue contre un rappel dans le panneau et un simple toast).

- **Les laisser ouverts**, choisi au départ : ils quittent l'accueil avec le projet, et reviennent s'il reprend.
- **Les archiver** : ils se retrouvent dans « Terminés et archivés ».
- **Pas de choix « les terminer »** : des tickets terminés le même jour, sans avoir été faits, fausseraient la courbe de l'[accueil](accueil.md).
- **Annuler**, Échap ou un clic dehors : le projet reste en cours, la date n'est pas enregistrée.
- **Après** : un toast avec « Annuler », qui remet la date et les tickets comme avant.
- **Sans question** : une date à venir, un projet sans ticket ouvert, ou un projet déjà terminé dont la date change.

### Frise des projets

![Frise des projets en thème clair : une ligne par projet et une barre de son début à sa fin, terminée par sa planète, sur trois ans](images/ecran-projets-frise-clair.png)

_Thème clair, avec un historique de trois ans._

Tous les projets, en cours et terminés, sur une même échelle de temps (proposition PT7 du canevas, retenue contre une section repliée, deux onglets, une grille commune et une frise dans la fenêtre).

- **Ligne** : le nom et la période à gauche (« depuis février 2025 », « juin à septembre 2025 »), la barre à droite, dans la couleur du projet. Un clic ouvre le projet.
- **Planète** : au bout de la barre. Grande et à aujourd'hui pour un projet en cours, petite et à sa date de fin pour un projet terminé.
- **Ordre** : les projets en cours d'abord, du plus récent au plus ancien, puis les terminés, le dernier fini en premier. Glisser ne change l'ordre que dans les cartes.
- **Échelle** : du premier début à aujourd'hui, sans défilement horizontal. Un repère par mois jusqu'à six mois, tous les deux mois jusqu'à un an, tous les trois mois jusqu'à dix-huit mois, puis un par année.
- **Sans date de début** : la barre part du premier ticket, sinon de la création du projet. Un projet terminé sans date de début ne montre que sa planète.

## Créer un projet

![Modale « Nouveau projet » en thème clair, au-dessus de la liste des projets : nom, couleur, dépôt GitHub, technologies, début, puis Annuler et Créer](images/ecran-projet-nouveau-clair.png)

_Thème clair._

![La même modale en nuit spatiale](images/ecran-projet-nouveau-nuit.png)

_Nuit spatiale._

« + Projet », dans l'en-tête de la liste, ouvre une **modale en verre** (retenue sur le canevas contre une carte dans la liste, la fiche vide et un panneau sous le bouton).

- **Verre** : celui des fenêtres de saisie (`glass-form-*`, [design system](design-system.md#verre)), comme la fenêtre d'un bloc.
- **Champs** : nom, [couleur](#couleur-dun-projet), dépôt GitHub, technologies et date de début. Seul le nom est obligatoire, et une couleur est déjà choisie. Le reste de la fiche se complète ensuite [sur place](#onglet-infos).
- **Créer**, ou Entrée dans un champ, crée le projet et ouvre son onglet Infos. Échap, la croix et « Annuler » ferment sans rien créer.
- **Erreur** : elle s'affiche sous son champ, la modale reste ouverte.
- **Adresse de la page** : l'API la déduit du nom, et ajoute « -2 » si elle est prise. Le projet n'est pas visible en ligne au départ.
- **Aucun projet** : la liste montre une planète, « Aucun projet » et un bouton qui ouvre la même modale.
- **Aucun ticket** : l'onglet Tickets d'un projet neuf montre « Aucun ticket » et un bouton « Créer un ticket ».

## Couleur d'un projet

![Onglet Infos avec le panneau « Couleur du projet » ouvert sous la planète du titre : sept planètes, celle du projet est entourée](images/ecran-projet-couleur-clair.png)

_Thème clair._

Chaque projet a une couleur **enregistrée avec lui**. Elle ne dépend plus de sa place dans la liste. Elle colore sa planète et le fond de son image partout : cartes, frise, titre, fil d'Ariane, accueil.

- **Sept couleurs**, dans cet ordre : bleu, cuivre, sarcelle, rose, violet, olive, gris ([valeurs](design-system.md#couleurs-de-projet)).
- **À la création** : une rangée de planètes sous le nom. La première couleur libre est déjà choisie ; si toutes sont prises, la moins utilisée. Deux projets peuvent avoir la même.
- **Ensuite** : un clic sur la planète du titre, depuis n'importe quel onglet, ouvre un panneau avec les sept planètes. Un clic change la couleur aussitôt, et le panneau reste ouvert. Échap, un nouveau clic sur la planète ou un clic dehors le ferme.
- **Repère** : au survol, un anneau `focus-ring` entoure la planète du titre, avec l'infobulle « Changer la couleur ». L'infobulle d'une couleur donne son nom et les projets qui l'ont déjà.
- **Jamais seule** : le nom du projet accompagne toujours sa planète. Certaines couleurs sont proches pour un œil daltonien.

## Supprimer un projet

![Fenêtre « Supprimer Dashboard Overkill ? » : 17 tickets et leurs 10 sous-tickets, 4 features, 3 blocs, puis un champ où taper le nom du projet, Annuler et Supprimer](images/ecran-projet-supprimer-clair.png)

_Thème clair._

![Fenêtre « Projets terminés et supprimés » en nuit spatiale : les projets terminés par année, puis une section « Supprimés » avec « effacé le 27 janvier » et un bouton Restaurer](images/ecran-projets-supprimes-nuit.png)

_Nuit spatiale._

Tout le projet part d'un coup, tickets compris, et reste **récupérable pendant 30 jours** (propositions SP2 et SP3 du canevas, retenues contre un refus tant qu'il reste des tickets, un clic maintenu et un bouton au bas de la fiche).

- **Menu « ⋯ »** : « Supprimer le projet », avec « Récupérable pendant 30 jours » dessous. La ligne est toujours active.
- **Fenêtre** : elle compte ce qui part avec le projet (tickets et sous-tickets, archivés compris, features, blocs) et rappelle que le dépôt GitHub n'est pas touché. Une ligne à zéro ne s'affiche pas. Sans rien à compter : « Ce projet est vide. »
- **Confirmer** : « Supprimer » est inactif tant que le nom tapé n'est pas celui du projet. Le champ a le focus à l'ouverture, et Entrée valide. Échap, « Annuler » ou un clic dehors ferme sans rien supprimer.
- **Après** : retour à la liste des projets, avec un toast « « nom » supprimé » et « Annuler ».
- **Où il disparaît** : des cartes, de la frise, du fil d'Ariane, du portfolio en ligne et de tout l'[accueil](accueil.md), courbe comprise.
- **Restaurer** : la fenêtre des [projets terminés](#projets-terminés) a une section « Supprimés » en bas, avec la date d'effacement. « Restaurer » remet le projet et ses tickets comme avant. La fenêtre s'appelle alors « Projets terminés et supprimés ».
- **Sans projet terminé** : le bouton de la page Projets devient « Supprimés 1 », avec une corbeille, et la fenêtre « Projets supprimés ».
- **Au bout de 30 jours**, l'effacement est définitif.

## Onglet Tickets

![Onglet Tickets en thème clair : liste En cours puis À faire à gauche, avec la feature sous chaque titre, et détail du ticket choisi à droite, avec sa description, ses sous-tickets et ses pièces jointes en vignettes](images/ecran-tickets-clair.png)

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

- Le rond à cocher de la liste, devant le titre, termine le ticket : pas de bouton « Terminer » (proposition R3 du canevas). À droite du titre, « Archiver ».
- Statut, priorité, feature et date de début, puis la [description](#description-dun-ticket), les sous-tickets et les [pièces jointes](#pièces-jointes).
- Le ticket choisi garde son fond de sélection dans la liste.
- Un **sous-ticket est un ticket** : le rond le coche, son titre l'ouvre dans le détail, où il se modifie, s'archive et reçoit ses propres sous-tickets. Le nom de son parent, au-dessus du titre, y ramène. Dans la liste, sa carte se déplie et sa ligne est marquée.
- Le menu « ⋯ », à droite d'« Archiver », [supprime le ticket](#supprimer-un-ticket).

Un ticket se modifie **sur place**, là où chaque valeur est affichée (proposition U1 du canevas, retenue contre un mode édition et une modale) :

| Valeur            | Geste                                                                                                                                                       |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Titre             | Un clic le remplace par un champ. Entrée valide, Échap annule                                                                                               |
| Description       | Un clic ouvre la saisie à sa place, voir [Description d'un ticket](#description-dun-ticket)                                                                 |
| Priorité, feature | Un menu sous la valeur, avec une coche sur la valeur du ticket. « Aucune » retire la feature, « Gérer les features » mène à la [fiche](#gérer-les-features) |
| Statut            | Un clic passe de « À faire » à « En cours », ou l'inverse                                                                                                   |

### Supprimer un ticket

![Fenêtre « Supprimer « Brancher la palette Ctrl K » ? » au-dessus de l'onglet Tickets : ses 3 sous-tickets partent avec lui, c'est définitif, Annuler et Supprimer](images/ecran-ticket-supprimer-clair.png)

_Thème clair._

- **Menu « ⋯ »** : « Supprimer le ticket » ouvre une fenêtre en verre, la même que pour un diagramme (proposition ST1 du canevas, retenue contre une question dans le menu et une suppression sans question).
- **Texte** : « Ses 3 sous-tickets partent avec lui. C'est définitif. » Sans sous-ticket : « C'est définitif. »
- **Clavier** : le focus est sur « Annuler » à l'ouverture. Échap ou un clic dehors ferme sans rien supprimer.
- **Après** : le ticket suivant de la liste s'ouvre, et un toast dit « Ticket supprimé », sans « Annuler ». Rien ne défait une suppression.

### Description d'un ticket

![Saisie de la description en nuit spatiale : le titre et les mots en gras prennent leur forme dans le champ, avec leurs signes Markdown en gris](images/ecran-ticket-description-nuit.png)

_Nuit spatiale, pendant la saisie._

La description est en Markdown. Elle s'écrit **sur place, mise en forme pendant la frappe** (proposition MD2 du canevas, retenue contre une barre de boutons et une grande fenêtre avec aperçu).

- **Lecture** : le texte est mis en forme, sans ses signes. Un clic ouvre la saisie. Sans description, « Ajouter une description ».
- **Saisie** : les titres (`##`), le gras, l'italique, le code et les listes prennent leur forme dans le champ. Leurs signes restent visibles, en `fg-muted`, et les puces en `accent-text`.
- **Hauteur** : le champ grandit avec le texte. C'est le panneau du détail qui défile.
- **Valider** : « Enregistrer » ou Ctrl Entrée. « Annuler » ou Échap rend l'ancien texte. Un texte vidé retire la description.

Un bloc de page garde sa [grande fenêtre](#contenu-dun-bloc) : ses textes sont plus longs et vont en ligne.

En GTK, un `GtkTextView` et des `GtkTextTag` suffisent : le texte du champ reste le Markdown, seules les étiquettes changent. Ne pas les reposer pendant la composition d'un accent (`preedit-changed`).

### Pièces jointes

![Une image jointe ouverte en grand au-dessus du ticket, avec son nom, son poids, Enregistrer sous, Fermer et une flèche de chaque côté](images/ecran-ticket-image-clair.png)

_Thème clair, une image ouverte._

Les fichiers sont des **vignettes sous les sous-tickets** (proposition PJ1 du canevas, retenue contre une ligne par fichier, un trombone près du titre et des fichiers dans le texte).

- **Vignette** : l'image elle-même, ou l'icône du type de fichier. Dessous, le nom sur une ligne, entier au survol, et le poids.
- **Ajouter** : le bouton « + » de la section, un fichier déposé sur le détail ou une image collée. Pendant le glisser, un cadre `focus-ring` en tirets couvre le détail : « Déposer pour joindre au ticket ». Sans fichier, la section n'a qu'une ligne « Ajouter un fichier ».
- **Envoi** : la vignette est estompée, avec une barre et « Envoi, 64 % ».
- **Fichier refusé** : bord et raison en `danger`, sous son nom. Les autres fichiers partent quand même.
- **Ouvrir une image** : en grand, dans une fenêtre en verre `glass-form-*`. Les flèches, à l'écran ou au clavier, passent d'une image à l'autre. Échap, la croix ou un clic à côté ferment.
- **Ouvrir un autre fichier** : dans l'application par défaut d'Ubuntu.
- **Retirer** : un bouton au survol ou au focus de la vignette. Un toast permet d'annuler.

## Onglet Infos

![Onglet Infos en thème clair : image, présentation et contenu de la page à gauche, puis portfolio, liens, technologies, features et période à droite, avec un crayon à côté des quatre derniers titres](images/ecran-infos-clair.png)

_Thème clair._

![Le même écran en nuit spatiale, avec le panneau de la période ouvert : début, fin et calendrier du mois](images/ecran-infos-periode-nuit.png)

_Nuit spatiale, période en cours de modification._

La fiche d'un projet se modifie **sur place**, section par section, comme un ticket (proposition X1 du canevas, retenue contre un mode édition, une fenêtre et un panneau latéral). Il n'y a pas de bouton « Modifier ».

| Valeur                         | Geste                                                                                                                                          |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Nom du projet                  | Un clic sur le titre le remplace par un champ                                                                                                  |
| Image principale               | Le bouton posé sur l'image ouvre un panneau avec son adresse web                                                                               |
| Titre de page, texte, adresse  | Un clic sur la présentation ouvre les trois champs, dans la langue de l'onglet choisi (FR, EN)                                                 |
| Contenu de la page             | Glisser un bloc par sa poignée change l'ordre. La corbeille apparaît au survol ou au clavier. « Ajouter un bloc » propose Texte, Démo ou Vidéo |
| Visible en ligne, Mis en avant | Deux interrupteurs                                                                                                                             |
| Liens                          | Le crayon, ou le bouton « + » d'un lien manquant, ouvre un panneau avec les deux adresses                                                      |
| Technologies                   | Le crayon ouvre une liste à cocher avec une recherche, qui crée aussi une technologie absente                                                  |
| Features                       | Le crayon, ou un clic sur une feature, ouvre un panneau ([détail](#gérer-les-features))                                                        |
| Période                        | Le crayon ouvre un panneau avec le début, la fin et un calendrier. « Projet en cours, sans fin » retire la date de fin                         |

- **Enregistrement** : un choix (interrupteur, technologie, date, ordre) s'applique tout de suite. Un texte attend « Enregistrer » ou Entrée, Ctrl Entrée dans une zone de plusieurs lignes. Échap annule.
- **Adresse refusée** : l'erreur s'affiche sous le champ, qui reste ouvert avec ce qui a été saisi.
- **Visible en ligne** : l'interrupteur ne s'active pas tant qu'aucune langue n'a son titre de page et son texte. La raison est écrite dessous, avec l'état de chaque langue.
- **Bloc supprimé** : un toast permet d'annuler.
- **Supprimer le projet** : dans le menu « ⋯ » à droite du titre ([Supprimer un projet](#supprimer-un-projet)).

Les **liens** (dépôt GitHub, site) sont des boutons carrés de 44 px avec une icône seule, leur nom en infobulle et pour les lecteurs d'écran. Un clic ouvre le lien. Un lien manquant est un bouton « + » en pointillés (proposition J2 du canevas).

### Gérer les features

![Onglet Infos en thème clair, panneau des features ouvert : un champ « Chercher ou créer », puis chaque feature avec sa couleur, son nombre de tickets et un crayon](images/ecran-infos-features-clair.png)

_Thème clair._

Les features d'un projet se gèrent sur sa fiche (proposition G2 du canevas, retenue contre le menu du ticket, une fenêtre et un onglet).

- **Section** : une pastille par feature, avec son point de couleur, dans l'ordre alphabétique. Un clic sur une pastille la modifie. Sans feature, la section dit « Aucune feature ».
- **Panneau** : le crayon l'ouvre sur un champ « Chercher ou créer » et la liste, avec le nombre de tickets non archivés de chacune.
- **Créer** : un nom absent de la liste propose « Créer « nom » ». Entrée suffit. La feature prend la première [couleur](design-system.md#couleurs-de-feature) libre. Entrée sur un nom déjà pris ouvre cette feature.
- **Modifier** : le nom et huit couleurs, puis « Enregistrer » ou Entrée. Les tickets suivent.
- **Supprimer** : la corbeille demande confirmation dans le panneau, avec le nombre de tickets qui perdent la feature, archivés compris. Aucun ticket n'est supprimé.
- **Nom déjà pris** : l'erreur s'affiche sous le champ, qui garde la saisie.
- **Depuis un ticket** : son menu « Feature » choisit seulement. Sa dernière ligne, « Gérer les features », ouvre la fiche sur ce panneau.

L'API demande un `slug` avec le nom, unique dans le projet : l'app le déduit du nom, à la création comme au renommage. Deux noms qui donnent le même `slug` comptent donc comme un doublon (409).

### Contenu d'un bloc

![Fenêtre d'un bloc de texte : titre et langue en haut, texte en Markdown à gauche, aperçu mis en forme à droite, Annuler et Enregistrer en bas](images/ecran-infos-bloc-clair.png)

_Fenêtre ouverte depuis le titre d'un bloc._

Un bloc s'écrit dans une **grande fenêtre** en verre `glass-form-*`, le texte à gauche et son résultat à droite, mis à jour pendant la saisie (proposition Z4 du canevas, retenue contre une liste avec détail, un bloc déplié dans la fiche et une page à part). Un clic sur le titre d'un bloc l'ouvre, « Ajouter un bloc » aussi.

- **Texte** : en Markdown. Des boutons posent les titres, le gras, l'italique, les listes, les liens et le code sur la sélection.
- **Langue** : FR et EN en haut à droite, avec un titre et un contenu chacune. Une seule langue suffit. Une langue commencée doit avoir les deux.
- **Démo et vidéo** : un champ « Adresse intégrée » sous le titre. L'aperçu en montre l'emplacement et l'adresse, sans charger la page.
- **Enregistrer**, ou Ctrl Entrée dans le texte, enregistre les deux langues et ferme. Une erreur s'affiche sous son champ et la fenêtre reste ouverte.
- **Fermer sans enregistrer** : la croix et Échap gardent la saisie. Le bloc est marqué « Non enregistré » dans la fiche, et la rouvrir la retrouve. « Annuler » l'abandonne.
- **Bloc ajouté** : il n'est créé qu'à l'enregistrement.

## Frise des terminés

![Frise en thème clair : une barre violette par ticket terminé, de novembre à décembre, le titre et les dates à côté de chaque barre, et un ticket déplié sur ses sous-tickets](images/ecran-tickets-frise-clair.png)

_Thème clair, un ticket déplié._

![La même frise en nuit spatiale](images/ecran-tickets-frise-nuit.png)

_Nuit spatiale._

Une deuxième vue de l'onglet Tickets, qui montre le travail fini dans le temps (proposition W3 du canevas). Deux icônes, « Liste » et « Frise des terminés », sont à gauche du bouton « Terminés ». L'onglet s'ouvre sur la liste.

- **Contenu** : les tickets de **premier niveau** terminés et non archivés, du plus ancien au plus récent. Ceux à faire et en cours n'y sont pas.
- **Barre** : du début (`start_date`) à la fin (`end_date`) du ticket, jours compris. Un jour seul garde une barre de 8 px au moins.
- **Point** : un ticket passé directement de « À faire » à « Terminé » n'a pas de date de début. C'est le cas courant d'un sous-ticket coché.
- **Titre et dates** : posés sur la frise, sans colonne à gauche. À droite de la barre par défaut, à gauche si la place manque, dans la barre si elle occupe presque toute la largeur. Le côté se choisit selon la largeur réelle du texte, sans passer sur la ligne « Aujourd'hui ».
- **Déplier** : la flèche montre les sous-tickets terminés sous le ticket, et ainsi de suite à chaque niveau. Leurs barres sont claires et plus fines. Un ticket sans sous-ticket terminé n'a pas de flèche.
- **Période** : dix semaines, avec un trait par lundi et une ligne « Aujourd'hui ». Les flèches avancent ou reculent de quatre semaines, « Aujourd'hui » revient au départ. Les mois et les dates restent en place quand les lignes défilent.
- **Période vide** : « Aucun ticket terminé sur cette période. »

### Ouvrir un ticket terminé

![Frise en thème clair avec un ticket ouvert : la frise est resserrée à gauche, et un panneau à droite montre le ticket, sa feature, ses dates, sa durée, sa description et ses sous-tickets](images/ecran-tickets-frise-ouvert-clair.png)

_Thème clair._

Un clic sur le titre, la barre ou le point ouvre le ticket dans un **panneau à droite** (proposition OF1 du canevas, retenue contre une fenêtre et une bulle sous la barre). La flèche ne sert plus qu'à déplier.

- **Frise** : elle se resserre et reste utilisable. Un clic sur un autre ticket change le panneau, un clic sur le même le ferme. Les dates quittent la frise, le panneau les donne. Le titre du ticket ouvert garde un fond de sélection.
- **Contenu** : feature, début, fin, durée, description, sous-tickets terminés avec leurs dates. Le début s'écrit « Non renseigné » quand il manque, et la durée disparaît.
- **Sous-ticket** : il s'ouvre dans le même panneau, depuis la frise ou depuis son parent. Le nom du parent, au-dessus du titre, y ramène.
- **Rond coché** : il remet le ticket en cours. Le ticket quitte la frise, et un toast permet d'annuler.
- **Archiver** : à droite du titre, avec le même toast. Un sous-ticket n'a pas ce bouton.
- **Fermer** : la croix ou Échap.

## Terminés et archivés

![Modale « Terminés et archivés » au-dessus de l'onglet Tickets : onglets Terminés et Archivés, recherche, tickets groupés par mois](images/ecran-tickets-termines.png)

_Modale ouverte depuis le bouton « Terminés »._

- Le bouton « Terminés », avec son compteur, est à droite des onglets.
- La modale a deux onglets, Terminés et Archivés, et une recherche. Les tickets sont groupés par mois.
- Un ticket terminé peut être remis en cours ou archivé, un ticket archivé peut être restauré.

## Onglet Diagrammes

![Onglet Diagrammes en thème clair : le schéma de la base remplit la page, son nom en haut à gauche, « PR ouverte » et « Ouvrir l'éditeur » à droite, trois vignettes en bas et le zoom](images/ecran-diagrammes-clair.png)

_Thème clair._

![Le même écran en nuit spatiale](images/ecran-diagrammes-nuit.png)

_Nuit spatiale._

Le diagramme remplit la page et **se lit dans l'app** (proposition DG3 du canevas, retenue contre des cartes, une liste avec aperçu, des lignes et une section de l'onglet Infos). Il **se modifie dans l'[éditeur web](../../diagram/README.md)**, ouvert dans le navigateur.

- **Toile** : fond pointillé. Glisser déplace, la molette zoome vers le pointeur. En bas à droite : « Zoom arrière », le pourcentage, « Zoom avant ». Un clic sur le pourcentage remontre tout le diagramme, comme à l'ouverture.
- **Schéma de base de données** : une table par cadre, avec ses colonnes et leur type. Le trait du haut a la couleur de son groupe. Les liens partent de la colonne et montrent le côté « un » et le côté « plusieurs ».
- **Diagramme libre** : des cadres arrondis au contour coloré, reliés par des flèches.
- **Nom**, en haut à gauche, avec le fichier s'il vient de GitHub, et la date de modification. Un clic sur le nom le modifie sur place : Entrée ou un clic ailleurs enregistre, Échap annule.
- **À droite** : « Ouvrir l'éditeur », puis un menu « ⋯ » (Renommer, Supprimer). « PR ouverte » s'affiche s'il y en a une, et l'ouvre dans le navigateur.
- **Vignettes**, en bas : une par diagramme, celle qui est ouverte est entourée. La bande défile quand elles ne tiennent plus. Un toast s'affiche au-dessus d'elle.
- **Supprimer** : une fenêtre demande confirmation. Sur GitHub : « Il est retiré du projet. Le fichier reste sur GitHub. » Sinon : « C'est définitif. »
- **Aucun diagramme** : « Aucun diagramme » et un bouton « Créer un diagramme ».

### Créer un diagramme

![Fenêtre « Nouveau diagramme » : nom, type (base de données ou libre), enregistré dans Overkill ou sur GitHub, puis dépôt, fichier et branche](images/ecran-diagramme-nouveau-clair.png)

« + Diagramme », dans l'en-tête, ouvre une fenêtre en verre.

- **Nom**, obligatoire.
- **Type** : « Base de données » (DBML) ou « Libre ».
- **Enregistré** : « Dans Overkill » ou « Sur GitHub ». Sur GitHub, il faut le dépôt (celui du projet est proposé), le fichier et la branche (`main` au départ).
- **« Créer et ouvrir »** crée le diagramme, l'affiche dans l'onglet et ouvre l'éditeur. Le bouton est inactif tant qu'un champ obligatoire est vide. Entrée valide, Échap ferme.

## Gabarits

| Élément                     | Valeur                                                                  |
| --------------------------- | ----------------------------------------------------------------------- |
| Liste                       | 384 px, réduite jusqu'à 250 px quand la fenêtre rétrécit                |
| Détail                      | Le reste de la largeur, 340 px au moins                                 |
| Écart entre liste et détail | `space-20`                                                              |
| Frise, ticket               | Ligne de 40 px, barre de 22 px                                          |
| Frise, sous-ticket          | Ligne de 30 px, barre de 14 px, puis 8 px au niveau suivant             |
| Frise, ticket ouvert        | Panneau de 340 px, à 20 px de la frise                                  |
| Carte d'un projet           | Deux colonnes, écart de 18 px, image de 104 px, 126 px au moins dessous |
| Frise des projets           | Ligne de 56 px, noms sur 232 px, barre de 6 px, planète de 24 ou 16 px  |
| Vignette d'un diagramme     | 142 px de large, aperçu de 66 px, bande de 700 px au plus               |
| Fenêtre d'un diagramme      | Création : 520 px de large. Suppression : 420 px                        |
| Fenêtre de suppression      | Projet : 460 px de large. Ticket : 440 px                               |
| Fenêtre de fin de projet    | 460 px de large                                                         |
| Fenêtre des terminés        | Projets : 820 px de large, 620 px de haut au plus                       |
| Modale de création          | 500 px de large                                                         |
| Fenêtre d'un bloc           | 1080 × 680 px au plus, à 32 px au moins du bord, deux colonnes égales   |
| Largeur de fenêtre vérifiée | 960 px. « Terminés » passe alors sous le titre                          |
| Nom de projet long          | Les onglets passent sous le titre s'ils ne tiennent plus sur sa ligne   |

## Dans le code

| Dossier ou fichier          | Rôle                                                                                     |
| --------------------------- | ---------------------------------------------------------------------------------------- |
| `services/projects.rs`      | `Projects` : tous les projets, ceux en cours, leur ordre, leurs tickets, la fiche        |
| `services/board.rs`         | `Board` : les tickets du projet ouvert, rangés par section, ses features, et les actions |
| `models/`                   | `Project`, `Ticket` : ce que les widgets affichent, sans type de l'API                   |
| `pages/projects/`           | La page des projets : cartes, frise, terminés et supprimés, modale de création (`new/`)  |
| `pages/project/`            | La page d'un projet : titre, choix de la couleur, onglets, bouton « Terminés »           |
| `pages/project/tickets/`    | L'onglet Tickets : liste, détail modifiable sur place, glisser-déposer, toast            |
| `pages/project/ticket_row/` | Une ligne de la liste, et la ligne d'un sous-ticket                                      |
| `pages/project/history/`    | La fenêtre « Terminés et archivés »                                                      |
| `pages/project/infos/`      | L'onglet Infos : présentation, blocs, liens, technologies, features, période             |
| `pages/project/bloc/`       | La fenêtre d'un bloc : Markdown, aperçu, langues                                         |
| `pages/project/delete/`     | La fenêtre « Supprimer le projet ? » : ce qui part avec lui, le nom à taper              |
| `pages/project/finish/`     | La fenêtre « Terminer le projet ? » : laisser ouverts ou archiver                        |
| `ui/split.rs`               | Le partage de la largeur entre liste et détail ([gabarits](#gabarits))                   |
| `ui/markdown_edit.rs`       | La description d'un ticket mise en forme pendant la frappe                               |
| `shell/header/`             | Le fil d'Ariane et le menu qui passe d'un projet à l'autre                               |

**Chargement.** Les projets sont lus à l'ouverture de la session, puis à chaque affichage de la liste. Les tickets sont lus à l'ouverture d'un projet ; un projet déjà ouvert montre ce qui a été lu, puis se relit. Il n'y a pas encore de rafraîchissement en arrière-plan. La première lecture, une coupure et un refus suivent [chargement-et-erreurs.md](chargement-et-erreurs.md#dans-le-code).

**Actions.** Une action appelle l'API, puis relit les tickets du projet : l'écran ne change qu'une fois l'action acceptée. Si l'appel échoue, rien ne change et un toast nomme ce qui n'a pas été fait ([action refusée](chargement-et-erreurs.md#action-refusée)). « Annuler » défait la dernière action terminée, archivée, rangée dans une carte ou sortie d'une carte, pendant les six secondes du toast. Une capture montre un dépôt sans geste avec l'action de développement `tickets.show-landing::before:<id>`, `end:doing`, `inside:<id>` ou `under:<id>` (devant ce sous-ticket, dans sa carte dépliée). Une capture de la frise passe par `project.view::timeline`, puis `timeline.toggle::<id>` pour déplier un ticket et `timeline.open::<id>` pour l'ouvrir dans le panneau.

**Sections.** L'API a des statuts, l'app des sections : « En cours » et « À faire » montrent les tickets des statuts de ces catégories, « Terminés » ceux de la catégorie terminée. Un ticket archivé n'apparaît que dans la fenêtre « Terminés et archivés ».

Ce que le code fait autrement que les maquettes, ou ne fait pas encore :

- **Rond du détail** : il termine un ticket, avec le toast qui annule. Sur un sous-ticket ouvert, il le coche ou le décoche, comme dans la liste. Le menu « ⋯ » reste à côté d'« Archiver ».
- **Lien manquant** : un seul bouton « + », « Ajouter un lien », après les liens présents. Il ouvre le panneau des deux adresses.
- **Frise, repères** : le lundi qui suit « Aujourd'hui » n'a pas de numéro, et un numéro s'efface quand « Aujourd'hui » le toucherait. Janvier porte son année, sauf près du bord droit. La semaine en cours est la neuvième des dix.
- **Frise, titre** : s'il ne tient ni à droite, ni à gauche, ni dans la barre, il reste à droite, ramené dans la frise.
- **Frise, ticket ouvert** : le panneau se lit seulement. Sans feature, il écrit « Aucune ». Sans description ni sous-ticket terminé, il s'arrête aux dates. Un clic sur un sous-ticket du panneau l'ouvre ; la flèche d'une ligne ne fait que déplier.
- **Frise, remettre en cours** : le rond coché remet en cours un ticket comme un sous-ticket. « Annuler » le termine de nouveau, mais l'API date alors sa fin du jour de l'annulation : il revient sur la frise à aujourd'hui, pas à sa date d'origine.
- **Frise, clavier** : Échap ferme le panneau quand le clavier est dans la frise. Après une ouverture ou une fermeture, le clavier reste sur le nom du ticket.
- **Frise, sous-ticket hors période** : il garde sa ligne, sans barre, son titre au bord le plus proche. Un sous-ticket coché sans date de fin prend celle de son parent.
- **Couleur d'un projet** : l'API garde un nom parmi sept (`blue`, `copper`, `teal`, `pink`, `purple`, `olive`, `grey`), et refuse toute autre valeur. L'app en tire une classe (`planet-olive`, `cover-olive`, `bar-olive`) ; les dégradés sont dans `data/style/marks.css`.
- **Changer la couleur** : la planète change tout de suite, partout. Si l'API refuse, elle revient et un toast le dit (« La couleur n'a pas pu être enregistrée »). Le panneau ne se parcourt pas avec les flèches : Tab passe d'une planète à l'autre.
- **Projets d'avant** : la migration leur a donné la couleur de leur rang (bleu, cuivre, sarcelle).
- **Nouveau ticket** : le bouton « + » ouvre un champ de titre dans la section. Entrée crée le ticket, Échap ou un champ vide annule. Il en va de même pour un sous-ticket.
- **Titre quitté sans valider** : le champ se referme si le titre n'a pas changé, et reste ouvert sinon. Rien n'est perdu ni enregistré en silence. Changer de ticket abandonne une modification en cours.
- **Feature d'un ticket à plusieurs étiquettes** : le menu remplace l'étiquette affichée et garde les autres.
- **Menus** : un menu GTK a sa propre surface et ne peut pas flouter la fenêtre derrière lui. Les menus (priorité, feature, changement de projet) posent donc le verre sur un fond opaque, au lieu du verre limpide du [design system](design-system.md).
- **Description** : lue avec le widget de l'aperçu d'un bloc (`ui::Markdown`), saisie dans un champ que `ui::markdown_edit` met en forme. Les étiquettes sont reposées sur tout le texte à chaque frappe.
- **Mis en forme dans le champ** : les titres, le gras, l'italique, le code en ligne et en bloc, les puces et les numéros de liste. Un lien, une citation et un texte barré y restent tels quels, et prennent leur forme à la lecture. Un lien ne s'ouvre pas.
- **Champ de la description** : trois lignes au moins. À l'ouverture, le curseur est à la fin du texte et le détail défile jusqu'à lui. L'interligne est celui du texte lu, plus aéré que la maquette. « Annuler » est un bouton sans contour.
- **Sans description** : un texte qui ne donne rien à lire (des blancs) montre aussi « Ajouter une description ».
- **Pièces jointes** : dans le détail d'un ticket de l'onglet Tickets. 20 Mo par fichier, tous les types : l'API décide (`ATTACHMENT_MAX_BYTES`), l'app refuse avant l'envoi un fichier vide ou plus lourd. Le compteur du titre ne compte que les fichiers joints.
- **Fichier refusé** : il reste affiché avec sa raison (« Plus de 20 Mo », « Fichier vide », « Fichier illisible », « Dossier refusé », « Serveur injoignable », « Envoi refusé ») jusqu'à ce que sa croix l'écarte.
- **Envoi d'un fichier** : chaque fichier part de son côté. Le pourcentage compte les octets remis au réseau et s'arrête à 99 % tant que l'API n'a pas répondu. Un envoi ne s'interrompt pas.
- **Vignettes** : quatre par ligne. L'app lit le fichier entier pour en tirer la vignette : l'API n'en sert pas de réduite.
- **Fichier collé** : Ctrl V joint les fichiers ou l'image du presse-papiers, nommée « Image collée.png ». Dans un champ de saisie, un texte copié avec eux se colle comme d'habitude.
- **Image en grand** : les flèches ne passent que par les images du ticket, et après la dernière vient la première. Une image que l'app ne sait pas décoder affiche « Image illisible ». « Enregistrer sous » n'existe que dans cette fenêtre.
- **Autre fichier** : il est copié dans le cache de l'utilisateur (`~/.cache/overkill/attachments`), puis ouvert par l'application par défaut. Rien ne vide ce dossier.
- **Fichier retiré** : l'API le garde 24 heures. « Annuler » du toast le remet à sa place ; passé le toast, rien dans l'app ne le montre.
- **Pièces jointes illisibles** : si la liste ne se lit pas, la section le dit en une ligne et propose « Réessayer ».
- **Pièces jointes ailleurs** : le panneau de la frise et la fenêtre des tickets archivés ne les montrent pas.
- **Sous-tickets** : la liste et le détail montrent un niveau à la fois. Un sous-ticket qui a les siens affiche leur avancement (« 1/2 »), et les montre une fois ouvert.
- **Ordre des sous-tickets** : celui des tickets d'une section, la colonne du statut puis la place. Un sous-ticket coché descend donc sous ceux qui restent. L'API tient une place par parent et par statut : un ticket déposé parmi des sous-tickets garde son statut et ne quitte pas son groupe, et le trait se pose là où il arrivera vraiment.
- **Trait entre les sous-tickets** : dès que le pointeur a passé la moitié de l'en-tête d'une carte dépliée. Au-dessus, le trait reste devant la carte.
- **Tenir une carte sur une autre** : 0,6 seconde sans bouger de plus de 8 pixels. Bouger revient au trait d'insertion. Seules les cartes du premier niveau reçoivent un ticket par ce geste.
- **Sous-ticket archivé** : il quitte son parent et apparaît dans « Archivés », d'où il se restaure sous son parent.
- **Suppression** : dans le menu « ⋯ » du détail, à côté d'« Archiver ». La fenêtre de confirmation est celle de `ui/dialog.rs`, qui servira aussi aux diagrammes. Avec un seul sous-ticket, elle dit « Son sous-ticket part avec lui. » Un ticket supprimé laisse le détail au suivant de la liste, ou au précédent s'il était le dernier ; un sous-ticket, à son parent.
- **Modification refusée** : le titre ou la description reste dans son champ, ouvert, en plus du toast.
- **Date d'un ticket archivé** : celle de sa dernière modification, l'API ne date pas l'archivage.
- **Infos** : la fiche se modifie sur place. Sans souris, rien ne change le rang d'un bloc.
- **Choix refusé** : un choix (interrupteur, technologie, date, rang) est montré tout de suite, puis envoyé. Les envois partent un par un, dans l'ordre. Si l'un échoue, un toast le dit, ceux qui attendaient sont abandonnés et la fiche est relue.
- **Présentation d'un projet** : le titre de page (`metaTitle`), le texte (`metaDescription`, 500 caractères au plus, la saisie s'arrête là) et l'adresse (`slug`) s'enregistrent ensemble, pour la langue affichée. Si l'enregistrement échoue, les champs restent ouverts avec ce qui a été saisi et le disent dessous. Changer de langue ou de projet abandonne la saisie en cours.
- **Adresse de la page** : minuscules, chiffres et tirets. Une adresse mal écrite, ou déjà prise par un autre projet, est dite sous son champ.
- **Projet visible en ligne** : vider le titre de page ou le texte de sa seule langue complète est refusé avant l'envoi, et dit sous les champs.
- **Nom du projet** : c'est le titre (`title`) de ses pages. Renommer change celui de chaque langue qui portait encore l'ancien nom, et laisse un titre traduit à part. Entrée enregistre, Échap ou un clic ailleurs annule.
- **Image principale** : l'app la télécharge depuis son adresse, 8 Mo et 15 secondes au plus. Pendant ce temps, ou si l'image est illisible, la planète reste affichée. Un panneau vidé retire l'image.
- **Adresse d'un lien ou d'une image** : elle commence par `http://` ou `https://` et a un nom de domaine. Un échec de l'enregistrement s'écrit sous le dernier champ du panneau.
- **Technologie créée** : l'API demande une couleur, que la maquette ne choisit pas. L'app pose un gris neutre (`#8A8FA3`). Entrée dans la recherche crée la technologie proposée, ou coche la seule qui reste dans la liste.
- **Période** : un jour choisi part tout de suite et le panneau reste ouvert. Une fin ne précède pas le début : un jour d'avant ne se choisit pas. Un début posé après la fin la retire.
- **Bloc supprimé** : l'API le supprime aussitôt. « Annuler » le recrée au même rang avec ses textes, sous un nouvel identifiant. Un carrousel ne se recrée pas : son toast n'offre pas d'annuler.
- **Aperçu d'un bloc** : le Markdown est lu par pulldown-cmark ([décision 0008](decisions/0008-rendu-du-markdown.md)). Un lien ne s'ouvre pas, une image est remplacée par son texte de remplacement, un tableau n'est pas mis en forme.
- **Boutons de mise en forme** : sans sélection, ils posent le mot « texte », sélectionné, prêt à être remplacé. Avec une sélection, le curseur se place après elle.
- **Enregistrer un bloc** : un bloc nouveau part en un appel. Un bloc existant en envoie un par changement, dans l'ordre : l'adresse intégrée, chaque langue écrite, puis chaque langue vidée. Le premier refus arrête la suite : la fenêtre reste ouverte avec la saisie et le dit en bas, à la place de « Non enregistré ». Ce qui est parti avant le refus reste enregistré.
- **Bloc ajouté** : sa ligne suit les blocs enregistrés, sans rang ni poignée. Sa corbeille l'abandonne, sans toast.
- **Saisie gardée d'un bloc** : par projet, tant que l'app reste ouverte. La ligne du bloc montre alors le titre saisi.
- **Carrousel** : sa fenêtre ne modifie que son titre et son texte, ses images ne sont pas gérées.
- **Contenu d'un bloc** : 100 000 caractères au plus, 200 pour son titre. La saisie s'arrête là.
- **Supprimer le projet** : la fenêtre compte les tickets, les features et les blocs quand elle s'ouvre. Si le compte échoue, elle ne s'ouvre pas et un toast le dit. Le texte s'accorde : « 1 ticket et ses 2 sous-tickets », « 3 tickets et leur sous-ticket ». Dans le nom à taper, majuscules et accents comptent, pas les espaces autour.
- **Projet supprimé** : son adresse de page reste prise pendant les 30 jours, un nouveau projet du même nom reçoit `-2`. Restauré, il reprend son ancien rang. « Restaurer » ferme la fenêtre, comme sur la maquette. Si l'API refuse, la ligne écrit « n'a pas pu être restauré » à la place de la date. L'API efface les projets de plus de 30 jours à son démarrage, puis toutes les six heures.
- **Sans projet en cours** : avec des projets supprimés, la page invite à créer un projet et garde le bouton « Supprimés ».
- **Features** : elles sont lues avec les tickets du projet. En attendant, la section est vide et son crayon inactif.
- **Ligne d'une feature** : le nom, le compteur et le crayon forment un seul bouton, qui ouvre la feature.
- **Feature créée, modifiée ou supprimée** : l'app attend la réponse de l'API, puis relit les features et les tickets. Un renommage n'envoie que ce qui a changé. Un échec qui n'est pas un doublon s'écrit aussi sous le champ ; celui d'une suppression passe par un toast.
- **Nom d'une feature** : 100 caractères au plus. Au renommage, un nom porté par une autre feature, à la casse près, est refusé avant l'envoi. Pour le `slug`, c'est l'API qui tranche.
- **Couleur hors des huit teintes** : aucune teinte n'est entourée. La feature garde sa couleur tant qu'une teinte n'est pas choisie.
- **Échap dans le panneau des features** : sur une feature ouverte ou sur la confirmation, il revient à la liste. Sur la liste, il ferme le panneau.
- **Nouveau projet** : l'action `win.new-project` ouvre la modale. « + Projet » n'est actif que sur la liste des projets. La liste est relue après la création, puis le projet s'ouvre sur Infos.
- **Couleur à la création** : les projets terminés comptent aussi pour dire qu'une couleur est prise.
- **Création refusée par l'API** : « Le projet n'a pas pu être créé » s'écrit à gauche des boutons, pas sous un champ. La saisie reste.
- **Technologie créée dans la modale** : elle entre dans le catalogue tout de suite, et y reste si la modale est annulée.
- **Date de début** : un jour choisi se change, mais ne se retire pas dans la modale.
- **Aucun ticket** : le message et « Créer un ticket » tiennent la place du détail dès qu'aucun ticket n'est à faire ni en cours. Le bouton ouvre la saisie d'un titre dans « À faire ».
- **Tickets d'une carte** : la liste lit les tickets et les features de chaque projet à l'ouverture de la page. En attendant, la carte ne montre ni compteur ni ticket.
- **Image d'une carte** : elle est téléchargée une fois par adresse. Tant qu'elle n'est pas lue, ou si elle est illisible, la carte garde sa planète.
- **Ticket ouvert depuis une carte** : l'action `win.open-ticket` ouvre le projet, et l'onglet Tickets montre ce ticket dès que les tickets sont lus. S'il n'est plus ouvert, le premier ticket est montré.
- **Ordre des projets** : la carte change de place tout de suite, et garde sa couleur. Si l'API refuse, la liste est relue et un toast le dit. L'ordre ne se change pas au clavier.
- **Ordre avec des projets terminés** : une carte se pose juste avant ou juste après celle visée dans la liste complète de l'API. Le rang envoyé compte donc les projets terminés, que les cartes cachent.
- **Projet terminé** : la date de fin est comparée au jour de l'ordinateur. `Projects` tient deux listes, tous les projets et ceux en cours. Les cartes et le fil d'Ariane lisent la seconde. Une date de fin enregistrée dans l'onglet Infos les met à jour aussitôt.
- **Terminer un projet** : la question compte les tickets de premier niveau à faire et en cours, tels que l'onglet Tickets les a lus. Une date choisie avant la fin de cette lecture s'enregistre sans question. Le panneau de la période se ferme quand la fenêtre s'ouvre. Les deux choix sont des boutons radio : les flèches passent de l'un à l'autre.
- **Fin enregistrée** : l'API pose la date et archive les tickets en un seul appel, qui passe en entier ou pas du tout. Un refus remet la fiche comme avant, avec un toast. Le toast compte les tickets archivés : « Projet terminé, un ticket archivé ». « Annuler » remet la date d'avant et ressort ces tickets-là, en un appel aussi.
- **Ouvrir un projet terminé** : il s'ouvre sur son onglet Infos, d'où qu'il soit ouvert (fenêtre, frise).
- **Fenêtre des projets terminés** : elle prend la hauteur de ses lignes, puis défile. Le nombre de tickets est celui des tickets terminés de premier niveau, non archivés. Un projet sans date de début montre « fin en mars 2026 ».
- **Frise des projets** : elle est redessinée à chaque lecture des projets. Un projet sans date de début part de son premier ticket, créé ou commencé, lu avec les tickets de chaque projet. Les repères défilent avec les lignes.
- **Que des projets terminés** : les cartes sont vides, sans message. Le bouton « Terminés » et la frise restent.
- **Bouton primaire de l'en-tête** : actif dans l'onglet Tickets seulement, « + Projet » et « + Diagramme » sont inactifs.

Captures avec les données de démonstration de l'API ([development.md](../../api/docs/development.md)) : voir les variables de développement du [README](../README.md#lancer-lapp).

## À définir

- **Archiver les tickets d'un projet terminé** : l'app archive les tickets un par un et enregistre la date à part. Dire quoi montrer si l'un des appels échoue, ou prévoir une route qui fait tout d'un coup.
- **Ordre avec des projets terminés** : l'API range tous les projets dans une seule liste, alors que les cartes n'en montrent qu'une partie. Le rang envoyé doit tenir compte des projets cachés.
- **Ouvrir un ticket depuis « Terminés et archivés »** : la maquette ne le prévoit pas encore.
- **Dessiner un diagramme dans l'app** : l'API n'a pas de routes, et le format de `layout_metadata` et du `freeform` reste à fixer ([diagrams.md](../../../docs/database/diagrams.md#à-définir)). À décider aussi : qui lit le DBML, l'API ou l'app, et où placer les tables qui n'ont pas encore de position.
- **Couleur d'un projet dans l'API** : le contrat n'a pas de champ. Le plus simple est une couleur comme celle des features (`ColorSchema`), limitée dans l'app aux sept valeurs. Les projets existants gardent celle que leur rang leur donne au moment du changement.
- **Changer l'ordre au clavier** : seul le glisser est prévu.
- **Enregistrer un bloc** : l'API a un appel par langue et un pour l'adresse intégrée. Dire quoi montrer si l'un d'eux échoue.
- **Saisie gardée** : une saisie non enregistrée ne survit pas à la fermeture de l'app.
- **Image principale** : le contrat n'accepte qu'une adresse web, pas l'envoi d'un fichier.
- **Annuler une suppression de bloc** : l'API supprime le bloc et ses traductions. Attendre la fin du toast avant de l'appeler, ou recréer le bloc.
- **Texte modifiable sur place** : rien ne le signale avant le survol.
- **Menus en verre** : garder le fond opaque, ou dessiner les menus dans la fenêtre pour retrouver le flou.
- **Glisser plus profond** : le glisser ne dépose pas dans un sous-ticket, ni dans la liste des sous-tickets du détail.
- **Supprimer un projet dans l'API** : elle refuse un projet qui a des tickets ou des features, et ne garde rien. Il faut une date de suppression, une route pour restaurer et un effacement au bout de 30 jours, fichiers joints compris. À choisir : ce que devient l'adresse de la page pendant ce délai.
- **Fichier retiré, après le toast** : l'API le garde 24 heures, mais rien ne permet de le retrouver une fois le toast parti.
- **États des pièces jointes sans maquette** : la liste qui ne se lit pas, un fichier refusé à écarter ou à renvoyer, un envoi à interrompre, le nom d'une image collée.
- **Pièces jointes hors du détail** : la frise des terminés et les tickets archivés.
- **Vignettes réduites** : l'API sert le fichier entier, que l'app lit pour chaque vignette.
- **Rafraîchissement** : quand relire les tickets d'un projet resté ouvert.
- **Onglet ouvert par défaut** : les maquettes ouvrent un projet sur Tickets.
- **Ticket avec plusieurs labels** : la ligne n'en montre qu'un.
- **Diagramme sans projet** : rendre le projet obligatoire, ou lui trouver une place.
- **Raccourcis clavier** : « G puis T » visait l'ancienne page Tickets.
