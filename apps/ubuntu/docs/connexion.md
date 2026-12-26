# Bienvenue et connexion

Les écrans affichés tant que personne n'est connecté. Le flux technique est décrit dans [owner-auth.md](../../../docs/security/owner-auth.md) et la [décision 0007](decisions/0007-session-et-appels-api.md), les couleurs et composants dans [design-system.md](design-system.md).

> Les images sont celles des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-connexion) (artefact privé). Les écrans sont codés dans [src/pages/onboarding/](../src/pages/onboarding/) : voir [Dans le code](#dans-le-code).

## Parcours

1. **Bienvenue**, au premier lancement seulement.
2. **Connexion**, avec un seul bouton « Continuer avec Google ».
3. **Attente**, pendant que la connexion se fait dans le navigateur.
4. **Connexion réussie**, puis ouverture de l'app.

![Écran de bienvenue en thème clair : système solaire au centre, titre « Bienvenue dans Overkill » et bouton « Commencer »](images/ecran-bienvenue-clair.png)

_Bienvenue, thème clair._

![Le même écran de bienvenue en nuit spatiale, sur fond sombre étoilé](images/ecran-bienvenue-nuit.png)

_Bienvenue, nuit spatiale._

![Écran de connexion en thème clair : logo, titre « Connexion » et bouton « Continuer avec Google » blanc](images/ecran-connexion-clair.png)

_Connexion, thème clair._

![Le même écran de connexion en nuit spatiale, avec le bouton Google sombre](images/ecran-connexion-nuit.png)

_Connexion, nuit spatiale._

![Écran d'attente en nuit spatiale : indicateur de progression, titre « Connexion dans le navigateur », boutons « Rouvrir la page » et « Annuler »](images/ecran-connexion-attente-nuit.png)

_Attente du navigateur, nuit spatiale._

## Mise en page

- Le contenu est centré, posé directement sur le fond de la fenêtre : pas de panneau en verre, pas de barre latérale.
- Les écrans suivent le thème de l'app (`clair`, `nuit` ou `systeme`). Au premier lancement, c'est donc celui d'Ubuntu.
- L'en-tête ne garde que le logo, « Overkill » et les contrôles de fenêtre.
- La bienvenue montre le système solaire du logo : le soleil, ses orbites et une planète par couleur de projet.
- Deux points sous le contenu indiquent l'étape, et permettent de revenir à la bienvenue.
- Le bouton Google suit la charte de Google : logo en couleurs, fond `#131314` en nuit et `#FFFFFF` en clair. Ce sont les seules couleurs hors tokens.

## Textes et états

| État                            | Titre                             | Texte                                                                                                     | Actions                  |
| ------------------------------- | --------------------------------- | --------------------------------------------------------------------------------------------------------- | ------------------------ |
| Démarrage, session inconnue     | Overkill                          |                                                                                                           |                          |
| Bienvenue                       | Bienvenue dans Overkill           | Projets, tickets et diagrammes, réunis au même endroit.                                                   | Commencer                |
| Connexion                       | Connexion                         | Avec un compte Google, sans mot de passe à créer.                                                         | Continuer avec Google    |
| Attente du navigateur           | Connexion dans le navigateur      | Choisir un compte Google dans la page qui vient de s'ouvrir. L'app prendra la suite toute seule.          | Rouvrir la page, Annuler |
| Connexion réussie               | Connexion réussie                 | Ouverture des projets…                                                                                    |                          |
| Session expirée ou révoquée     | Session expirée                   | La session a expiré ou a été révoquée. Il faut se reconnecter.                                            | Continuer avec Google    |
| Compte refusé par l'API (403)   | Ce compte n'a pas accès           | Overkill est réservé à son propriétaire. Réessayer avec un autre compte Google.                           | Continuer avec Google    |
| Refus ou délai côté Google      | Connexion interrompue             | Google n'a pas confirmé la connexion, ou le délai de 5 minutes est dépassé.                               | Continuer avec Google    |
| API injoignable                 | Le serveur ne répond pas          | L'API d'Overkill est injoignable. Vérifier qu'elle est lancée et que le PC est connecté au réseau.        | Réessayer, Annuler       |
| Trousseau indisponible          | Trousseau indisponible            | Overkill y garde la connexion. Vérifier que le trousseau d'Ubuntu est déverrouillé, puis réessayer.       | Réessayer, Annuler       |
| App compilée sans client Google | Connexion indisponible            | Cette version d'Overkill a été compilée sans client Google. Il faut le renseigner, puis recompiler l'app. | Retour                   |
| Navigateur impossible à ouvrir  | Le navigateur ne s'est pas ouvert | La connexion se fait dans le navigateur. Vérifier qu'un navigateur par défaut est choisi dans Ubuntu.     | Continuer avec Google    |
| Autre refus de l'API            | Connexion refusée par le serveur  | L'API d'Overkill n'a pas accepté la connexion. Réessayer dans un instant.                                 | Continuer avec Google    |

Une session expirée ramène à la connexion sans repasser par la bienvenue.

Deux pages s'affichent dans le navigateur, à la fin de la connexion :

| Résultat | Titre                      | Texte                                                          |
| -------- | -------------------------- | -------------------------------------------------------------- |
| Réussite | Cet onglet peut être fermé | La connexion est faite. La suite se passe dans Overkill.       |
| Échec    | Connexion refusée          | Cet onglet peut être fermé. Il faut réessayer depuis Overkill. |

## Dans le code

L'écran est un seul widget, `Onboarding` ([src/pages/onboarding/](../src/pages/onboarding/)). La fenêtre le montre à la place de la coque tant que sa propriété `done` est fausse.

- **Étape affichée.** [step.rs](../src/pages/onboarding/step.rs) la déduit de la session (`state`, `signing-in`, `failure`) et de la page choisie, bienvenue ou connexion. Il porte aussi les textes du tableau ci-dessus. Le widget ne garde aucun autre état.
- **Boutons.** Ils déclenchent les actions de l'application (`app.sign-in`, `app.reopen-sign-in-page`, `app.cancel-sign-in`, `app.restore-session`, `app.dismiss-session-failure`). Une action indisponible grise son bouton.
- **Réessayer** relance la vérification du démarrage si c'est elle qui a échoué, sinon la connexion. Au démarrage, **Annuler** renonce à cette vérification et montre la connexion.
- **Bienvenue vue.** La préférence `welcome-seen` est écrite dès que la bienvenue est quittée, par « Commencer », par le second point ou par une connexion.
- **Connexion réussie** reste 1,9 s à l'écran. Une session reprise au démarrage ouvre l'app sans passer par cette étape.
- **Accessibilité.** Chaque étape est annoncée au lecteur d'écran, en alerte pour une erreur. Le focus va au bouton principal de l'étape. L'animation d'arrivée du contenu disparaît quand les animations sont réduites.
- **Pages du navigateur.** Deux fichiers HTML autonomes, dans [src/services/pages/](../src/services/pages/). Ils reprennent les couleurs des tokens à la main, et les polices du système si Montserrat et Inter n'y sont pas installées.

Pour voir une étape sans la provoquer, `OVERKILL_ONBOARDING=<étape>` la fige (build de debug). Les étapes : `demarrage`, `bienvenue`, `connexion`, `attente`, `reussi`, `expiree`, `refus`, `interrompue`, `serveur`, `trousseau`, `sans-client`, `sans-navigateur`, `rejet`. `OVERKILL_ONBOARDING=app` ouvre l'app sans compte Google.

```bash
OVERKILL_ONBOARDING=attente OVERKILL_THEME=nuit cargo run
```

Les tests de `step.rs` couvrent le choix de l'étape. Ceux de `imp.rs` pilotent le vrai widget avec une session branchée sur un faux serveur, de la bienvenue à l'ouverture de l'app : ils ont besoin d'un écran.

## À définir

- **Connexion avec un vrai compte Google** : le parcours n'a tourné que sur un faux serveur.
