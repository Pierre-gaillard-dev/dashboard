# Paramètres et menu du compte

La fenêtre des réglages de l'app desktop et le menu ouvert depuis le compte, en bas de la barre latérale. Les couleurs et composants sont dans [design-system.md](design-system.md), la connexion dans [connexion.md](connexion.md), les sessions côté API dans [owner-auth.md](../../../docs/security/owner-auth.md).

> Les images sont des maquettes. Version interactive sur le [canevas](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB#page-reglages) (artefact privé). Pas encore codé : l'app a une page Paramètres avec le thème et la barre latérale, et aucun menu du compte.

## Fenêtre Paramètres

![Fenêtre Paramètres en verre au-dessus de l'accueil : quatre rubriques à gauche, les trois thèmes en vignettes et l'interrupteur de la barre latérale à droite](images/ecran-parametres-clair.png)

_Apparence._

![Rubrique Appareils en nuit spatiale : trois appareils connectés, celui en cours marqué « Cet appareil », les autres avec un bouton « Déconnecter »](images/ecran-parametres-appareils-nuit.png)

_Appareils connectés, nuit spatiale._

![Rubrique Raccourcis au-dessus d'un projet : la liste des raccourcis avec leurs touches](images/ecran-parametres-raccourcis-clair.png)

_Raccourcis clavier._

Une **fenêtre en verre** (proposition RG3 du canevas, retenue contre une page de cartes, une page à rubriques et un panneau dans le compte) s'ouvre par-dessus la page en cours, qui reste en place derrière.

- **Ouvrir** : « Paramètres » dans la barre latérale ou `Ctrl ,`. Elle s'ouvre alors sur Apparence. Le menu du compte et `Ctrl ?` ouvrent directement une autre rubrique.
- **Fermer** : la croix, Échap ou un clic à côté. Le focus revient où il était.
- **Barre latérale** : l'entrée surlignée reste celle de la page derrière.
- **Taille** : 780 × 480 px, les rubriques sur 210 px. Une rubrique plus longue défile dans la fenêtre.
- **Enregistrement** : un réglage s'applique tout de suite, sans bouton.

| Rubrique   | Contenu                                                                                                                                            |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Apparence  | Le thème en trois vignettes : « Comme Ubuntu » (par défaut), « Clair », « Nuit spatiale ». « Replier la barre latérale », le même réglage que `F9` |
| Appareils  | Les sessions ouvertes, celle de l'app en premier                                                                                                   |
| Raccourcis | La liste des raccourcis, en lecture seule                                                                                                          |
| Compte     | Nom, adresse, état de synchronisation et « Se déconnecter »                                                                                        |

La version de l'app est écrite en bas des rubriques. Les vignettes de thème sont à livrer en SVG : la coupe en biais de « Comme Ubuntu » n'existe pas en CSS GTK.

### Appareils

- **Une ligne par session** : une icône selon la plateforme (`ubuntu`, `android`, `web`), un nom, puis la dernière utilisation. L'app en cours porte « Cet appareil » et sa date de connexion.
- **Nom d'un navigateur** : l'API enregistre l'en-tête `User-Agent` complet. L'app en tire un nom court, comme « Chrome sur Linux ».
- **Déconnecter** : la ligne disparaît, sans confirmation. L'appareil retrouve ses données en se reconnectant.
- **Refus** : la ligne reste et l'erreur s'écrit dedans. Un toast serait caché par la fenêtre.
- **Pendant la lecture** : trois lignes grises, selon les règles de [chargement-et-erreurs.md](chargement-et-erreurs.md#première-lecture).
- **Serveur perdu** : « Appareils non lus » avec « Réessayer », dans la rubrique. Les autres rubriques restent utilisables.

## Menu du compte

![Menu du compte ouvert au-dessus de l'accueil : nom, adresse, « Synchronisé à l'instant », appareils connectés, raccourcis clavier et « Se déconnecter »](images/ecran-menu-compte-clair.png)

_Le menu, thème clair._

Un **menu court** (proposition CM1 du canevas, retenue contre un menu avec le choix du thème et un accès direct aux paramètres) s'ouvre d'un clic sur le bloc compte.

- **En haut** : l'avatar, le nom, l'adresse et l'état de synchronisation avec son heure.
- **« Appareils connectés »**, avec leur nombre, et **« Raccourcis clavier »** ouvrent la fenêtre Paramètres sur leur rubrique.
- **« Se déconnecter »** ramène à la page de connexion, sans confirmation.
- **Fermer** : Échap, un clic à côté ou un second clic sur le compte.
- **Barre latérale repliée** : le bloc compte ne garde que l'avatar, avec la pastille de synchronisation dessus. Le menu s'ouvre au même endroit et passe par-dessus la page.

« Paramètres » n'est pas dans le menu : l'entrée est juste au-dessus du compte, dans la barre latérale.

## Coque allégée

Deux éléments quittent la coque :

- **La cloche de notifications** : l'app n'a qu'un utilisateur et rien à lui annoncer que l'état du compte ou un toast ne dise déjà.
- **L'entrée Activité** : la page est remise à plus tard. L'entrée reviendra avec elle.

Les images des autres pages de la doc montrent encore les deux.

## À définir

- **Nom du compte absent** : le nom vient désormais de l'API. Reste le texte à montrer quand une session n'en a pas (le code montre le début de l'adresse).
- **Paramètres dans Ctrl K** : « Ouvrir les paramètres » n'est pas dans les actions de [recherche.md](recherche.md).
- **Petite fenêtre** : ce que devient la fenêtre Paramètres sous 780 px de large.

## Dans le code

La fenêtre, le menu du compte et la coque allégée sont codés.

| Dossier ou fichier               | Rôle                                                    |
| -------------------------------- | ------------------------------------------------------- |
| `shell/settings/`                | La fenêtre Paramètres et ses quatre rubriques           |
| `shell/sidebar/`                 | Le bloc compte et son menu                              |
| `shell/sync.rs`                  | L'état du serveur en mots : « Synchronisé à l'instant » |
| `services/devices.rs`            | Les appareils connectés : lecture, noms, déconnexion    |
| `shortcuts.rs`                   | Les raccourcis que la rubrique Raccourcis écrit         |
| `ui/keys.rs`                     | Les touches d'un raccourci                              |
| `data/illustrations/theme-*.svg` | Les trois vignettes de thème                            |

**Ouverture.** L'action `win.open-settings` prend la rubrique en cible : `appearance`, `devices`, `shortcuts` ou `account`. Si la fenêtre est déjà ouverte, elle change de rubrique. L'action est inactive tant que personne n'est connecté, et la fenêtre se ferme quand la session se ferme.

**Vignettes.** Les trois SVG sont tracés d'après les cotes de la maquette, en attendant ceux de la maquette elle-même : les remplacer sous le même nom suffit.

**Voile.** Derrière la fenêtre, le voile est celui du design system (`scrim`). Les autres fenêtres de l'app gardent celui de libadwaita, plus sombre.

**Appareils.**

- Ils sont relus à chaque ouverture de la rubrique et du menu du compte. Une liste déjà lue reste affichée pendant sa relecture.
- Ordre : l'app, puis du dernier utilisé au plus ancien.
- L'app Ubuntu s'appelle « App Ubuntu », avec le nom du poste dessous. Un téléphone porte son nom, avec « App Android » dessous. Un navigateur porte le nom tiré de son en-tête `User-Agent`, avec « Navigateur » dessous.
- Dernière utilisation : « utilisé aujourd'hui », « hier », « il y a 6 jours », puis le jour au-delà de 30 jours. « jamais utilisé » si l'API n'en connaît pas.
- Refus : la ligne écrit « L'appareil n'a pas été déconnecté. » à la place de son détail, et son bouton reste.
- Un appareil déjà déconnecté ailleurs (404) quitte la liste comme un autre.

**État du serveur.** Le menu et la rubrique Compte écrivent « Synchronisé à l'instant » moins d'une minute après la dernière réponse du serveur, « Synchronisé à 14 h 32 » ensuite, « Synchronisation » pendant un appel, et « Hors ligne · données de 14 h 32 » pendant une coupure. Un autre jour est nommé : « le 30 décembre à 14 h 32 ».

**Raccourcis.** La rubrique n'écrit que les raccourcis qui fonctionnent :

| Raccourci | Effet                                 |
| --------- | ------------------------------------- |
| `Ctrl K`  | Ouvrir la recherche                   |
| `N`       | Nouveau ticket, dans l'onglet Tickets |
| `F9`      | Replier la barre latérale             |
| `Ctrl ,`  | Ouvrir les paramètres                 |
| `Ctrl ?`  | Afficher les raccourcis               |
| `Échap`   | Fermer une fenêtre                    |

« G puis A » et « G puis P » attendent leur confirmation ([recherche.md](recherche.md#à-définir)).

**Écarts.**

- Le nom du compte vient de l'API, qui le garde à la connexion Google (`name` de `GET /v1/auth/me`, [owner-auth.md](../../../docs/security/owner-auth.md#nom-du-compte)). Une session ouverte avant ce changement n'a pas de nom : l'app montre alors le début de l'adresse, et « Compte » tant que l'adresse n'est pas lue (`shell/account.rs`). Le texte de ce repli reste à valider.
- La fenêtre garde 780 px : la fenêtre de l'app ne descend pas sous 960 px.
- « Afficher les raccourcis » est ajouté à la liste : le menu du compte montre son raccourci.
