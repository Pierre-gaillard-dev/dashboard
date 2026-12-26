# Bienvenue et connexion

Les écrans affichés tant que personne n'est connecté. Le flux technique est décrit dans [owner-auth.md](../../../docs/security/owner-auth.md) et la [décision 0007](decisions/0007-session-et-appels-api.md), les couleurs et composants dans [design-system.md](design-system.md).

> Ce sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-connexion) (artefact privé).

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

| État                          | Titre                        | Texte                                                                                               | Actions                  |
| ----------------------------- | ---------------------------- | --------------------------------------------------------------------------------------------------- | ------------------------ |
| Démarrage, session inconnue   | Overkill                     |                                                                                                     |                          |
| Bienvenue                     | Bienvenue dans Overkill      | Projets, tickets et diagrammes, réunis au même endroit.                                             | Commencer                |
| Connexion                     | Connexion                    | Avec un compte Google, sans mot de passe à créer.                                                   | Continuer avec Google    |
| Attente du navigateur         | Connexion dans le navigateur | Choisir un compte Google dans la page qui vient de s'ouvrir. L'app prendra la suite toute seule.    | Rouvrir la page, Annuler |
| Connexion réussie             | Connexion réussie            | Ouverture des projets…                                                                              |                          |
| Session expirée ou révoquée   | Session expirée              | La session a expiré ou a été révoquée. Il faut se reconnecter.                                      | Continuer avec Google    |
| Compte refusé par l'API (403) | Ce compte n'a pas accès      | Overkill est réservé à son propriétaire. Réessayer avec un autre compte Google.                     | Continuer avec Google    |
| Refus ou délai côté Google    | Connexion interrompue        | Google n'a pas confirmé la connexion, ou le délai de 5 minutes est dépassé.                         | Continuer avec Google    |
| API injoignable               | Le serveur ne répond pas     | L'API d'Overkill est injoignable. Vérifier qu'elle est lancée et que le PC est connecté au réseau.  | Réessayer, Annuler       |
| Trousseau indisponible        | Trousseau indisponible       | Overkill y garde la connexion. Vérifier que le trousseau d'Ubuntu est déverrouillé, puis réessayer. | Réessayer, Annuler       |

Une session expirée ramène à la connexion sans repasser par la bienvenue.

Deux pages s'affichent dans le navigateur, à la fin de la connexion :

| Résultat | Titre                      | Texte                                                          |
| -------- | -------------------------- | -------------------------------------------------------------- |
| Réussite | Cet onglet peut être fermé | La connexion est faite. La suite se passe dans Overkill.       |
| Échec    | Connexion refusée          | Cet onglet peut être fermé. Il faut réessayer depuis Overkill. |

## À définir

- **Autres erreurs** : app compilée sans client Google, navigateur impossible à ouvrir, autre refus de l'API.
