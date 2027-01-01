# Chargement et erreurs

Ce que montre l'app desktop pendant une lecture, quand le serveur ne répond pas et quand une action est refusée. Les mêmes règles valent pour toutes les pages. Les erreurs de connexion Google sont dans [connexion.md](connexion.md), les couleurs et composants dans [design-system.md](design-system.md).

> Les images sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-etats) (artefact privé). Pas encore codé : l'app montre un rond qui tourne pendant une lecture, et un toast sans « Réessayer » après un refus.

| Situation                             | Ce qui s'affiche                                 |
| ------------------------------------- | ------------------------------------------------ |
| Première lecture d'une page           | Les contours de la page                          |
| Relecture, données déjà affichées     | Rien dans la page, « Synchronisation » au compte |
| Serveur perdu, données déjà affichées | La fenêtre « Connexion perdue »                  |
| Serveur perdu, rien à afficher        | Une éclipse et « Le serveur ne répond pas »      |
| Action refusée                        | Un toast avec « Réessayer »                      |

L'état du serveur se lit toujours sous le nom du compte : Synchronisé, Synchronisation, Hors ligne.

## Première lecture

![Onglet Tickets pendant la lecture, en thème clair : le titre et les onglets du projet, puis des formes grises à la place de la liste et du détail](images/ecran-chargement-tickets-clair.png)

_Onglet Tickets._

![Accueil pendant la lecture, en nuit spatiale : la date, les cartes et les orbites, avec des formes grises à la place des chiffres et des planètes](images/ecran-chargement-accueil-nuit.png)

_Accueil, nuit spatiale._

Les **contours de la page** (proposition CH1 du canevas, retenue contre une orbite animée et une page vide) : des formes grises aux places et aux tailles du contenu, pour que rien ne bouge à son arrivée.

- **Ce qui est déjà connu reste** : le titre de la page, les onglets, l'en-tête. Les compteurs (« Terminés 7 ») attendent la lecture.
- **Pages dessinées** : accueil, liste des projets, Infos, Tickets, frise, Diagrammes et Ctrl K.
- **Attente** : les contours n'apparaissent qu'après 200 ms. Une lecture plus courte ne montre rien.
- **Arrivée** : le contenu apparaît en `duration-float` (fondu + 4 px).
- **Une seule fois** : une page déjà lue garde son contenu pendant une relecture.
- **Mouvement** : l'ensemble pulse lentement (1,8 s). Fixe sous « réduire les animations ».
- **Lecteur d'écran** : les formes sont ignorées, la page annonce « Chargement ».

Dans [Ctrl K](recherche.md), les projets, diagrammes et actions sont cherchés tout de suite. Le groupe Tickets passe en dernier avec trois lignes grises, et l'aperçu d'un projet se passe des compteurs. « Aucun résultat » attend la fin de la lecture.

## Connexion perdue

![Fenêtre « Connexion perdue » au-dessus des tickets : « Le serveur ne répond pas. Les données affichées datent de 14 h 32. », avec « Continuer en lecture » et « Réessayer »](images/ecran-connexion-perdue-clair.png)

_La fenêtre._

![Le même écran une fois la fenêtre fermée : « Hors ligne » sous le nom du compte, avec un bouton pour réessayer](images/ecran-connexion-lecture-clair.png)

_Après « Continuer en lecture »._

Une **fenêtre** (proposition HL3 du canevas, retenue contre un bandeau et un encart au-dessus du compte) s'ouvre quand une relecture échoue alors que la page a des données.

- **Réessayer** : le bouton passe à « Essai en cours ». Au retour du serveur, la fenêtre se ferme et la page est à jour. Sinon elle reste ouverte.
- **Continuer en lecture**, ou Échap : la fenêtre se ferme et ne revient pas pour la même coupure. « Hors ligne » reste sous le nom du compte, avec un bouton « Réessayer ».
- **Pendant la coupure** : les pages déjà lues s'ouvrent. Une page jamais lue montre l'éclipse. Une action donne le toast d'une action refusée.
- **Retour tout seul** : l'app réessaie d'elle-même et ferme la fenêtre si le serveur répond.
- **Jamais deux messages** : si la coupure est découverte par une action, c'est le toast qui s'affiche, pas la fenêtre.

## Rien à afficher

![Onglet Tickets sans données : une éclipse sombre cerclée de lumière, « Le serveur ne répond pas », une phrase et le bouton « Réessayer »](images/ecran-serveur-injoignable-clair.png)

_Dans un projet._

![Le même état sur l'accueil, en nuit spatiale](images/ecran-serveur-injoignable-nuit.png)

_Accueil, nuit spatiale._

La page n'a jamais été lue et le serveur ne répond pas. Le contenu laisse place à une **éclipse** (proposition ER2 du canevas, retenue contre un message seul et les contours de la page), au titre « Le serveur ne répond pas », à « Vérifier que l'API d'Overkill est lancée et que le PC est connecté au réseau. » et au bouton « Réessayer ».

Le titre de la page et les onglets restent.

L'éclipse est une « bague » : un disque sombre, un anneau de lumière et un éclat en haut à droite (proposition EC1 du canevas, retenue contre une couronne, un horizon et deux planètes). Elle est fixe et ignorée par le lecteur d'écran. Un dessin par thème, `eclipse.svg` et `eclipse-nuit.svg`, dans `data/illustrations/`. `gtk::Svg` les affiche à l'identique, flous compris (essayé avec GTK 4.22.4). Ils ne sont pas encore déclarés dans `resources.gresource.xml`.

## Action refusée

![Toast en bas de l'onglet Tickets : « Le ticket n'a pas été terminé », avec « Réessayer » et une croix](images/ecran-action-refusee-clair.png)

Un **toast** (proposition AR1 du canevas, retenue contre un message sur la ligne du ticket et une fenêtre). L'écran garde ou retrouve ce qui est enregistré : un ticket non terminé reste en cours.

- **Texte** : ce qui n'a pas été fait, nommé. « Le ticket n'a pas été terminé », « Le ticket n'a pas été archivé », « La couleur n'a pas été enregistrée ».
- **Réessayer** refait la même action. Il n'apparaît que si elle peut aboutir : serveur injoignable ou en panne, pas un refus définitif.
- **Durée** : il reste jusqu'à « Réessayer », la croix, ou la prochaine action. Un succès, lui, part au bout de six secondes.
- **Saisie** : un champ ou une fenêtre garde ce qui a été écrit et dit l'erreur sur place, comme [aujourd'hui](projets-et-tickets.md). Pas de toast en plus.

## Gabarits

| Élément                      | Valeur                                                                                     |
| ---------------------------- | ------------------------------------------------------------------------------------------ |
| Forme grise                  | `neutral-soft`. Texte : 10 px de haut (8 px pour une ligne secondaire), bouts ronds        |
| Fenêtre « Connexion perdue » | 440 px de large, verre `glass-form-*`, voile `scrim`                                       |
| Éclipse                      | Image de 580 × 520 px, lueur comprise ; disque de 188 px. Titre 24 px, texte 15 px dessous |
| Toast                        | 46 px de haut, à 30 px du bas, icône en `danger`                                           |
| « Hors ligne »               | Pastille et icône en `warning`                                                             |

## À définir

- **Rythme des essais** automatiques pendant une coupure, et l'heure affichée si les données datent d'un autre jour.
- **Garder les données d'une session à l'autre** : aujourd'hui rien n'est gardé sur l'ordinateur, donc un démarrage sans serveur mène à l'éclipse.

## Dans le code

Codé pour l'[accueil](accueil.md#dans-le-code), la liste des projets, les onglets Infos, Tickets et frise des terminés, les appareils connectés des [paramètres](parametres.md#appareils) et la [recherche Ctrl K](recherche.md#dans-le-code). L'onglet Diagrammes n'est pas encore construit : ses contours viendront avec lui.

| Dossier ou fichier                 | Rôle                                                                            |
| ---------------------------------- | ------------------------------------------------------------------------------- |
| `services/link.rs`                 | `Link` : l'état du serveur, appris à chaque appel, et les signaux d'une coupure |
| `services/session.rs`              | Distingue une lecture d'une action, réessaie seul pendant une coupure           |
| `services/board.rs`, `projects.rs` | Gardent ce qui a été lu : une relecture qui échoue ne vide rien                 |
| `ui/skeleton.rs`                   | Les contours : formes grises, attente de 200 ms, pulsation, arrivée du contenu  |
| `ui/eclipse.rs`                    | L'éclipse, son texte et « Réessayer »                                           |
| `ui/toast.rs`                      | Le toast : succès avec « Annuler », refus avec « Réessayer » et sa croix        |
| `pages/attempt.rs`                 | Lance une action et dit son refus dans le toast de la page                      |
| `pages/*/contours.rs`              | La disposition des contours d'une page                                          |
| `shell/lost.rs`                    | La fenêtre « Connexion perdue »                                                 |
| `shell/sidebar/`                   | L'état du serveur sous le nom du compte, et son bouton « Réessayer »            |

**État du serveur.** Un appel sans réponse met l'app hors ligne ; la première réponse la remet en ligne et fait relire la liste des projets et le projet ouvert. « Synchronisation » ne s'affiche que si un appel dure plus de 200 ms, ou pendant un essai demandé, montré au moins 600 ms. Une erreur du serveur (5xx) ne change pas l'état : l'action peut être refaite, mais l'app n'est pas hors ligne.

**Essais automatiques.** Pendant une coupure, l'app réessaie après 5, 10 puis 20 secondes, puis toutes les 30 secondes. L'action `win.retry-link` lance un essai tout de suite.

**Ce qui est gardé.** La liste des projets, et pour chaque projet ouvert ses tickets, ses features et sa fiche, restent en mémoire jusqu'à la fermeture de la session ou de l'app. Un projet rouvert les montre tout de suite, puis se relit. Rien n'est écrit sur le disque.

**Fenêtre « Connexion perdue ».** Elle ne s'ouvre que si la coupure est découverte par une relecture. Des données lues un autre jour sont datées « du 30 décembre à 14 h 32 ».

**Action refusée.** Chaque action a son texte : « Le ticket n'a pas été terminé », « Le bloc n'a pas été déplacé », « La période n'a pas été enregistrée ». Le toast s'efface quand une autre action part vers l'API ; une lecture ne l'efface pas. Le titre et la description d'un ticket, comme la création d'un ticket, passent par le toast : ils n'ont pas de message sur place. Dans la fiche d'un projet, un choix refusé remet ce qui était enregistré.

**Écarts.**

- Au démarrage sans serveur, la session ne peut pas s'ouvrir : l'app montre l'étape « serveur » de la connexion, pas l'éclipse.
- L'éclipse s'affiche aussi quand la première lecture est refusée par le serveur, par exemple pour un projet supprimé ailleurs.
- L'image de la fiche fait 178 px de haut dans ses contours, comme dans la page, et non 148 px.

Une capture des contours demande un serveur lent, et celle d'une coupure un serveur arrêté en cours de route : aucune action de développement ne les force.
