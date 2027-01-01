# Accueil

La première page de l'app desktop : ce qui est en cours, tous projets confondus. Les écrans d'un projet sont dans [projets-et-tickets.md](projets-et-tickets.md), les couleurs et composants dans [design-system.md](design-system.md).

> Les images sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-accueil) (artefact privé). La page n'est pas encore codée : l'app montre une page d'attente.

![Accueil en thème clair : trois chiffres en haut, le système solaire des projets à gauche, la courbe des tickets terminés et les tickets en cours à droite](images/ecran-accueil-clair.png)

_Thème clair._

![Le même accueil en nuit spatiale](images/ecran-accueil-nuit.png)

_Nuit spatiale._

Des **cartes en verre** autour du système solaire des projets (proposition AC9 du canevas, avec la courbe par mois AC11). Le titre est la date du jour. L'en-tête n'a pas de bouton primaire : un ticket se crée dans son projet.

Les projets sont personnels et avancent par périodes, parfois avec des semaines sans rien. Les chiffres et la courbe doivent rester lisibles avec quelques tickets par mois : pas de mesure par jour ni par semaine.

## Chiffres

| Chiffre              | Dessous                                                                                                                              |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| En cours             | « dont 1 urgent », ou « aucun urgent »                                                                                               |
| À faire              | « dans 3 projets »                                                                                                                   |
| Terminés en 30 jours | « 3 les 30 jours d'avant ». À zéro, quand le dernier a été terminé (« le dernier il y a 3 mois »). Jamais : « aucun pour l'instant » |

Seuls les tickets de premier niveau comptent, comme dans le reste de l'app.

## Système des projets

- Chaque projet **en cours** est une planète autour du soleil, avec son nom et son état : « 2 en cours », sinon « 2 à faire », sinon « Aucun ticket ».
- La planète grossit avec les tickets en cours (46, 59 puis 72 px à partir de deux).
- Un clic ouvre le projet. Le survol entoure la planète et atténue les tickets en cours des autres projets.
- Un [projet terminé](projets-et-tickets.md#projets-terminés) n'y est plus. Ses tickets ne comptent plus dans « En cours » ni « À faire », mais restent dans « Terminés en 30 jours » et dans la courbe.
- Un [projet supprimé](projets-et-tickets.md#supprimer-un-projet) disparaît de toute la page, courbe comprise, et y revient s'il est restauré.
- Les places sont fixes et vont dans l'ordre des projets. Il y en a **sept**, calculées pour que rien ne se chevauche. Les projets suivants ne sont que dans la page Projets.
- Chaque planète a la [couleur de son projet](projets-et-tickets.md#couleur-dun-projet).
- Rien ne bouge : les planètes ne tournent pas.

![Accueil avec sept projets : sept planètes de couleurs différentes autour du soleil](images/ecran-accueil-sept-clair.png)

_Sept projets, toutes les places prises._

## Courbe des tickets terminés

![Accueil avec un historique de presque trois ans : la courbe commence en 2024 et compte par trimestre](images/ecran-accueil-historique-clair.png)

_Avec l'historique repris des commits._

- Une seule courbe, tous projets confondus, terminés compris, d'après la date de fin des tickets.
- **Elle commence au premier ticket terminé**, et couvre au moins les douze derniers mois. À droite du titre : « 12 derniers mois », ou « Depuis mars 2024 ».
- **Un point par mois** jusqu'à dix-huit mois. Au-delà, un point par trimestre, sinon la courbe devient illisible.
- Repères : l'initiale de chaque mois sur douze mois, puis l'année en janvier.
- Seuls le maximum et le dernier point portent leur nombre. Au survol, un point donne sa période et son nombre.
- Trait `accent-text` de 2 px, remplissage `accent` à 10 %, ligne de base `line`. Le lissage ne descend jamais sous zéro et ne dépasse pas les points.

Pour que la courbe ne commence pas en décembre 2026, les anciens tickets seront reconstitués depuis les commits : [reprise de l'historique](../../../docs/features/kanban.md#reprise-de-lhistorique).

## Tickets en cours

- Tous les tickets en cours, les urgents d'abord, avec leur projet, leur drapeau d'urgence et l'avancement de leurs sous-tickets. La carte défile si besoin.
- Un clic ouvre le ticket dans son projet. Le rond le termine, avec un toast pour annuler ; les chiffres, la courbe et les planètes suivent.
- Quand rien n'est en cours, la carte devient **« À faire ensuite »** : le premier ticket à faire de chaque projet.

## États vides

![Accueil avec des projets mais rien de commencé : les chiffres à zéro, une phrase à la place de la courbe et la carte « À faire ensuite »](images/ecran-accueil-debut-clair.png)

_Des projets, mais rien de commencé._

![Accueil sans projet : le soleil et ses orbites vides, « Aucun projet » et le bouton « Créer un projet »](images/ecran-accueil-vide-clair.png)

_Aucun projet._

- **Aucun ticket terminé** : « La courbe démarre au premier ticket terminé. » remplace la courbe.
- **Aucun ticket** : « Aucun ticket. Un ticket se crée dans son projet. »
- **Aucun projet** : le soleil et ses orbites, sans planète ni chiffre, et « Créer un projet », qui ouvre la [modale](projets-et-tickets.md#créer-un-projet).

## Données

Tout vient de l'API actuelle : la liste des projets, puis les tickets de chacun, avec leur statut et leurs dates. Il n'y a pas de route propre à l'accueil : il faut lire les tickets de tous les projets.

## À définir

- **Lecture des tickets** : un appel par projet suffit pour quelques projets. Avec tout l'historique, une route qui donne directement les chiffres serait plus légère.
- **Un seul projet non lu** : dire quoi montrer si les autres le sont. Sinon, voir [chargement-et-erreurs.md](chargement-et-erreurs.md).
- **Petite fenêtre** : l'ordre des cartes quand la largeur manque.

## Dans le code

La page est codée ([pages/home/](../src/pages/home/)) et suit cette maquette. Ce qui précise ou s'écarte :

**Lecture.** Sans route propre, `Projects` lit après la liste des projets les tickets et les features de chacun : deux appels par projet. La page est relue à chaque retour sur l'accueil.

- Les [contours](chargement-et-erreurs.md#première-lecture) restent tant que tous les projets ne sont pas lus.
- Un projet dont les tickets ne sont pas lus à la première lecture : la page montre le serveur injoignable. À une relecture, ce qui était lu reste affiché. C'est le choix d'attente pour « Un seul projet non lu ».

**Chiffres.**

- Un ticket compte s'il est de premier niveau et non archivé. Terminé, il lui faut une date de fin, passée ou du jour.
- Sans rien d'ouvert : « aucun ticket » sous « en cours » et sous « à faire ».
- « le dernier il y a 3 semaines » jusqu'à 60 jours, puis en mois, sans passer aux années.

**Système.**

- Les orbites sont dessinées par le widget ; les planètes sont des boutons, atteints au clavier. Le focus d'une planète vaut son survol.
- Dans une carte plus petite que 520 px, les orbites et les places se resserrent ; les planètes, les noms et le soleil gardent leur taille. C'est le choix d'attente pour « Petite fenêtre » : les cartes gardent leur ordre.
- Un nom long est coupé à 176 px.

**Courbe.**

- Le widget dessine la courbe, ses repères et ses nombres. Le lissage est monotone entre deux points : il ne descend pas sous zéro et ne dépasse aucun point.
- Passé dix-huit mois, la période commence au début d'un trimestre. Le dernier trimestre peut être incomplet.
- Au survol, la période et le nombre du point remplacent « 12 derniers mois » à droite du titre.

**Tickets.**

- Le rond termine le ticket dans la première colonne des terminés ; « Annuler » le remet à sa place. Un refus est dit par le toast ([action refusée](chargement-et-erreurs.md#action-refusée)).
- « À faire ensuite » garde le rond : il termine le ticket sans passer par « en cours ».
- Une ligne survolée prend le fond de survol de l'app, pas l'anneau de la maquette.

**En-tête.** Le bouton primaire et son séparateur sont masqués sur l'accueil.

**Pas vérifié à l'écran** : le survol d'une planète, d'un ticket et d'un point de la courbe. Les tests couvrent leur effet, pas leur rendu.
