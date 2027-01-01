# Organisation du code

> La coque (fenêtre, barre latérale, en-tête, navigation, préférences) fonctionne. La session (`services/`) sait se connecter et appeler l'API. L'accueil et les écrans d'un projet lisent et modifient les données de l'API.

## Arborescence

```
apps/ubuntu/
├── Cargo.toml
├── openapi-to-rust.toml          # Configuration de la génération du client de l'API
├── build.rs                      # Génère la CSS depuis les tokens, compile gabarits et ressources, lit .env
├── .env.example                  # Réglages lus à la compilation : client Google, adresse de l'API
├── packaging/                    # Le paquet .deb et son dépôt apt : lanceur, scripts de construction, image du dépôt
├── data/                         # Tout ce qui n'est pas du code
│   ├── resources.gresource.xml   # Liste de ce qui est embarqué dans le binaire
│   ├── dev.overkill.Dashboard.gschema.xml  # Schéma des préférences
│   ├── style/                    # Styles partagés : base, verre, boutons, contrôles, badges, pastilles, pages, panneaux, toast
│   ├── icons/                    # Phosphor regular, logo, logo de Google
│   ├── illustrations/            # Le système solaire de la bienvenue et l'éclipse du serveur injoignable, en clair et en nuit
│   └── fonts/                    # Montserrat et Inter, avec leur licence
├── src/
│   ├── main.rs                   # Enregistre les ressources, démarre l'application
│   ├── config.rs                 # Identifiant de l'app
│   ├── application.rs            # L'app : actions, raccourcis, thème, préférences
│   ├── settings.rs               # Charge les préférences (GSettings)
│   ├── navigation.rs             # Les routes de l'app
│   ├── shortcuts.rs              # Les raccourcis clavier que les paramètres écrivent
│   ├── tokens.rs                 # Les tokens dont le code a besoin (durées), générés au build
│   ├── dates.rs                  # Dates en français : « 17 décembre », « 22 déc. »
│   ├── fonts.rs                  # Déclare les polices embarquées à Pango
│   ├── dev.rs                    # Outils de développement (builds de debug seulement)
│   ├── testing.rs                # Ce dont un test de widget a besoin (tests seulement)
│   ├── window/                   # La fenêtre : connexion ou coque, pile des pages, navigation
│   ├── ui/                       # Design system, sans métier
│   │   ├── nav_item/             # Un dossier par widget (voir plus bas)
│   │   ├── split.rs              # Partage la largeur entre une liste et son détail
│   │   ├── rail.rs               # Pose des repères le long d'un axe, à une fraction de la largeur
│   │   ├── text_edit.rs          # Zone de texte d'un texte modifié sur place (touches, contenu)
│   │   ├── toast.rs              # Message bref en bas d'une page : « Annuler » si l'action se défait, « Réessayer » si elle est refusée
│   │   ├── skeleton.rs           # Les contours d'une page pendant sa première lecture, et l'arrivée du contenu lu
│   │   ├── eclipse.rs            # L'éclipse d'une page jamais lue, quand le serveur ne répond pas
│   │   ├── month.rs              # Un mois en grille, du lundi au dimanche, où choisir un jour
│   │   ├── planet.rs             # La couleur d'un projet : teinte d'une planète, rangée de planètes à choisir
│   │   ├── markdown.rs           # Un texte en Markdown : son découpage en blocs, et le widget qui les affiche
│   │   ├── markdown_edit.rs      # Un champ où le Markdown prend sa forme pendant la frappe
│   │   ├── form.rs               # L'erreur écrite sous un champ de formulaire
│   │   ├── keys.rs               # Les touches d'un raccourci, côte à côte
│   │   ├── dialog.rs             # La fenêtre de confirmation ; un clic à côté ferme une fenêtre
│   │   └── dot.rs                # Point de couleur (feature d'un ticket)
│   ├── shell/                    # Barre latérale et menu du compte, en-tête, fenêtre Paramètres (settings/),
│   │                             #   fenêtre « Connexion perdue », recherche Ctrl K (palette/)
│   ├── pages/                    # Un dossier par écran : onboarding (bienvenue et connexion), home (accueil),
│   │                             #   projects (liste), project (onglets Infos, Tickets, Diagrammes).
│   │                             #   attempt.rs dit une action refusée dans le toast de la page
│   ├── models/                   # Objets de données affichés : Project, Ticket, Attachment
│   ├── services/                 # Session, stockage du jeton, état du lien avec le serveur, projets, tickets,
│   │                             #   pièces jointes et appareils connectés lus dans l'API
│   └── api/                      # Client HTTP généré depuis le contrat OpenAPI : ne pas modifier
└── docs/
```

## Repères GTK

- **Application, fenêtre, arbre de widgets.** L'app crée une fenêtre, qui contient un arbre de widgets : des objets natifs qui restent en mémoire, pas une vue recalculée.
- **Un seul fil pour l'interface.** Tous les widgets vivent sur le fil de la boucle principale. Un appel réseau part ailleurs et son résultat revient sur ce fil.
- **Actions.** Une commande (« nouveau ticket », « aller aux tickets ») est une action nommée, déclarée sur l'app ou la fenêtre, à laquelle on attache un raccourci. La [palette Ctrl K](recherche.md) en lance quelques-unes. Voir [Actions de la coque](#actions-de-la-coque).
- **Ressources.** Gabarits, CSS, polices et icônes sont compilés dans le binaire, sous le chemin `/dev/overkill/Dashboard`. libadwaita charge de lui-même `style.css` et GTK le dossier `icons/` qui s'y trouvent.
- **Modèles de liste.** Une liste GTK n'affiche que des objets GObject : d'où le dossier `models/`.
- **Préférences.** GSettings garde des clés typées, décrites par un schéma. Une clé se lie à une propriété de widget ou s'expose en action, sans code intermédiaire.

## Navigation et préférences

Décrites par la [décision 0004](decisions/0004-navigation-par-actions-preferences-gsettings.md).

- Une **route** ([navigation.rs](../src/navigation.rs)) s'écrit comme un chemin : `home`, `projects`, `project/<id>` ([décision 0006](decisions/0006-navigation-par-projet.md)).
- La fenêtre garde **une page par route** dans un `GtkStack`. Tous les projets partagent la même page.
- Au-dessus, une pile à deux enfants : la bienvenue et la connexion ([connexion.md](connexion.md#dans-le-code)) tant que personne n'est connecté, la coque ensuite. La coque est construite dès le lancement, et reste cachée jusque-là.
- Afficher une route met à jour la pile, le fil d'Ariane de l'en-tête et l'entrée surlignée de la barre latérale. Un projet ouvert surligne « Projets ». Une route vers un projet inconnu est ignorée.
- Les paramètres ne sont pas une route : `win.open-settings` ouvre leur fenêtre par-dessus la page en cours, dont l'entrée reste surlignée ([parametres.md](parametres.md#dans-le-code)).

### Changement de thème

Le thème change en fondu, sur la durée `duration-theme`. Juste avant le changement, la fenêtre rend son image dans l'ancien thème, la pose par-dessus son contenu et la fait disparaître (`Window::fade_from_current_look`).

Une transition CSS sur les couleurs ne suffit pas : libadwaita suspend les transitions CSS pendant un changement de thème.

Limites : le fondu ne joue pas sous « réduire les animations », ni quand c'est Ubuntu qui change de thème alors que l'app est réglée sur « Système ».

### Actions de la coque

| Action                                 | Effet                                                  | Raccourci          |
| -------------------------------------- | ------------------------------------------------------ | ------------------ |
| `win.navigate('<route>')`              | Affiche une page. Son état est la route affichée       |                    |
| `win.open-settings('<rubrique>')`      | Ouvre la fenêtre Paramètres sur une rubrique           | `Ctrl ,`, `Ctrl ?` |
| `win.open-ticket('<projet>/<ticket>')` | Ouvre un projet sur un de ses tickets                  |                    |
| `win.open-palette`                     | Ouvre ou ferme la recherche Ctrl K                     | `Ctrl K`           |
| `win.new-ticket`                       | Ouvre la saisie d'un ticket, dans l'onglet Tickets     | `N`                |
| `win.new-project`                      | Ouvre la modale « Nouveau projet »                     |                    |
| `win.sidebar-collapsed`                | Replie la barre latérale en rail d'icônes (préférence) | `F9`               |
| `win.retry-link`                       | Réessaie de joindre le serveur, puis relit les pages   |                    |
| `app.color-scheme('<thème>')`          | `clair`, `nuit` ou `systeme` (préférence)              |                    |
| `app.quit`                             | Ferme les fenêtres, ce qui enregistre leur taille      | `Ctrl Q`           |

La maquette remplace la page `settings` par une fenêtre, et retire la cloche et l'entrée Activité ([parametres.md](parametres.md)).

Le bouton primaire de l'en-tête appelle `win.new-project` sur la liste des projets et `win.new-ticket` dans un projet. Il est masqué sur l'accueil. La pilule de recherche de l'en-tête appelle `win.open-palette`.

`win.open-ticket` suit l'état du ticket : en cours ou à faire, son détail ; terminé, la frise à la période de sa fin ; archivé, la fenêtre « Terminés et archivés » sur son titre. La recherche ne fait rien elle-même : elle rend à la fenêtre une commande, qui passe par ces actions ([recherche.md](recherche.md#dans-le-code)).

`Ctrl ,` ouvre les paramètres sur Apparence, `Ctrl ?` sur Raccourcis. « N » n'est pas attaché à son action : la fenêtre lit la touche après le widget qui a le focus, pour qu'une lettre tapée dans un champ y reste, et l'ignore tant qu'une fenêtre ou un menu est ouvert.

### Ajouter une page

1. Créer son dossier dans `pages/` et l'inscrire dans `pages/mod.rs` et `data/resources.gresource.xml`.
2. Poser les classes `glass-panel` et `page` sur sa racine ([page.css](../data/style/page.css)).
3. Dans `Window::add_pages`, l'ajouter à la pile sous le nom de sa route.

Pour une nouvelle route, ajouter aussi une variante à `Route` et une entrée `NavItem` dans le gabarit de la barre latérale.

### Ajouter une préférence

1. Déclarer la clé dans `data/dev.overkill.Dashboard.gschema.xml`.
2. La lier à une propriété (`settings.bind`) ou l'exposer en action (`settings.create_action`).
3. Poser son contrôle dans la rubrique Apparence de la fenêtre Paramètres ([shell/settings/](../src/shell/settings/)), relié à l'action par `action-name`.

## Découpage d'un widget

Chaque widget est une sous-classe GObject ([décision 0003](decisions/0003-widgets-gobject-sans-relm4.md)), dans son propre dossier :

| Fichier     | Contenu                                                                               |
| ----------- | ------------------------------------------------------------------------------------- |
| `mod.rs`    | Le type public (`glib::wrapper!`), son constructeur, ses méthodes et ses `connect_…`  |
| `imp.rs`    | L'implémentation : propriétés, signaux, liaison au gabarit, comportement              |
| `<nom>.blp` | Le gabarit : la structure du widget, en Blueprint                                     |
| `<nom>.css` | Le style du widget. Uniquement des variables issues des tokens, aucune valeur en dur. |

Nommage, pour le widget `nav_item/` :

| Élément             | Nom               | Pourquoi                                                                    |
| ------------------- | ----------------- | --------------------------------------------------------------------------- |
| Type Rust           | `NavItem`         |                                                                             |
| Type GObject        | `OverkillNavItem` | Les noms de types GObject sont globaux : préfixe `Overkill`                 |
| Nom CSS             | `nav-item`        | Sélecteur du widget dans sa CSS (`app-sidebar`, `app-header` pour la coque) |
| Méthode d'un signal | `connect_…`       | Seul endroit où le nom du signal apparaît en chaîne                         |

Ajouter un widget : créer son dossier, l'inscrire dans le `mod.rs` parent, ajouter son `.ui` à `data/resources.gresource.xml`, et appeler son `ensure_type()` dans le `class_init` du widget dont le gabarit le cite.

Le verre n'est pas un widget : ce sont des **classes CSS** (`glass-panel`, `glass-card`, `glass-pill`) posées sur n'importe quel conteneur. De même pour les boutons (`btn`, `btn-primary`…) et les badges.

## Couches

| Dossier                     | Rôle                                                                                          | Peut utiliser                 |
| --------------------------- | --------------------------------------------------------------------------------------------- | ----------------------------- |
| `ui/`                       | Composants du [design system](design-system.md#composants) : NavItem, plus tard Badge, Toast… | GTK et libadwaita seulement   |
| `shell/`                    | La coque commune à tous les écrans                                                            | `ui/`, `models/`, `services/` |
| `pages/`                    | Un écran par dossier, avec les widgets qui lui sont propres                                   | `ui/`, `models/`, `services/` |
| `models/`                   | Objets de données GObject, pour les listes et les liaisons de propriétés                      | rien d'interne                |
| `services/`                 | Session, synchronisation, jeton. Convertit les types de l'API en `models/`                    | `api/`, `models/`             |
| `api/`                      | Client HTTP et types générés depuis `packages/shared/openapi.yaml`                            | rien d'interne                |
| `application.rs`, `window/` | Assemblent le tout                                                                            | tout                          |

Règles (pas encore vérifiées par un outil) :

- `ui/` ne connaît ni le métier ni l'API : un composant du design system reçoit des valeurs, pas un ticket.
- Un widget n'appelle jamais `api/` directement : il passe par `services/`.
- Les types générés de l'API ne sortent pas de `services/` : les widgets ne voient que `models/`.

## Client de l'API

`src/api/` est généré par openapi-to-rust depuis `packages/shared/openapi.yaml` ([décision 0005](decisions/0005-client-api-openapi-to-rust.md)). Il est commité, et jamais modifié à la main.

| Fichier              | Contenu                                                                      |
| -------------------- | ---------------------------------------------------------------------------- |
| `types.rs`           | Les schémas du contrat : `Ticket`, `TicketUpdate`, `Project`…                |
| `client.rs`          | `HttpClient`, une méthode par route (`list_projects`), et les types d'erreur |
| `REQUIRED_DEPS.toml` | Les dépendances dont ce code a besoin, à reporter dans `Cargo.toml`          |

Après une modification du contrat (`pnpm generate` à la racine), depuis `apps/ubuntu` :

```bash
openapi-to-rust generate
```

Si `REQUIRED_DEPS.toml` a changé, reporter ses lignes dans `Cargo.toml`.

Dans un corps de mise à jour, un champ `Option<Option<T>>` a trois états : `None` ne touche pas au champ, `Some(None)` le vide, `Some(Some(v))` le remplace.

Une réponse à plusieurs formes dans le contrat (`anyOf`) est décodée par un code généré plus strict : il exige que la réponse se réécrive à l'identique, et refuse donc une date à la seconde ronde (`…:40.000Z`). Seul le renouvellement de la session est dans ce cas. `services/auth.rs` l'appelle sans le client généré et décode lui-même la réponse.

## Session et appels à l'API

`src/services/` est le seul dossier qui parle à l'extérieur ([décision 0007](decisions/0007-session-et-appels-api.md)).

| Fichier          | Rôle                                                                                        | Connaît GTK |
| ---------------- | ------------------------------------------------------------------------------------------- | ----------- |
| `session.rs`     | `Session`, l'objet que l'interface observe. Traduit le reste en propriétés                  | Oui         |
| `auth.rs`        | Les jetons : connexion, reprise, renouvellement, appel authentifié                          | Non         |
| `google.rs`      | La connexion Google : PKCE, port local, échange du code. Ses pages HTML sont dans `pages/`  | Non         |
| `token_store.rs` | Le jeton de renouvellement dans le trousseau                                                | Non         |
| `runtime.rs`     | Le runtime tokio, dans ses propres fils                                                     | Non         |
| `projects.rs`    | `Projects` : la liste des projets, le résumé des tickets de chacun, la fiche d'un projet    | Oui         |
| `board.rs`       | `Board` : les tickets du projet ouvert et leurs actions. Le rangement est une fonction pure | Oui         |
| `attachments.rs` | `Attachments` : les fichiers joints aux tickets, les envois en cours, le contenu déjà lu    | Oui         |

**Un fichier joint part hors du client généré.** `auth.rs` écrit lui-même la requête `multipart` de `createAttachment` : le client généré envoie le fichier d'un bloc, sans dire où en est l'envoi. La requête et ses réponses restent celles du contrat. Les appels de fichiers, envoi comme lecture, n'ont pas de durée maximale : ils s'arrêtent après 30 secondes de silence. Une lecture accepte une réponse de 21 Mo au plus, au lieu des 8 Mo du client généré.

L'application crée une seule `Session` (`Application::session()`) et reprend celle du lancement précédent au démarrage.

**Un widget lit la session par ses propriétés**, et agit par les actions de l'application :

| Propriété    | Valeur                                                                                                   |
| ------------ | -------------------------------------------------------------------------------------------------------- |
| `state`      | `Unknown` au démarrage, puis `SignedOut` ou `SignedIn`                                                   |
| `signing-in` | Vrai pendant que l'utilisateur se connecte dans le navigateur                                            |
| `email`      | L'email du compte connecté                                                                               |
| `failure`    | Le type du dernier échec (`SessionFailure`). L'interface choisit le texte ([connexion.md](connexion.md)) |

| Action                        | Effet                                                           | Disponible quand                    |
| ----------------------------- | --------------------------------------------------------------- | ----------------------------------- |
| `app.sign-in`                 | Ouvre la connexion Google dans le navigateur                    | Déconnecté, hors connexion en cours |
| `app.reopen-sign-in-page`     | Rouvre la page Google                                           | Connexion en cours                  |
| `app.cancel-sign-in`          | Abandonne la connexion en cours                                 | Connexion en cours                  |
| `app.sign-out`                | Révoque la session et l'oublie                                  | Connecté                            |
| `app.restore-session`         | Réessaie la reprise du démarrage                                | État inconnu, après un échec        |
| `app.dismiss-session-failure` | Efface l'échec. Depuis l'état inconnu, mène à l'état déconnecté | Après un échec                      |

Si l'API ou le trousseau ne répond pas au démarrage, l'état reste `Unknown` avec un échec : la session enregistrée n'est pas oubliée.

**Un service de données appelle l'API par `Session::call`**, depuis le fil de l'interface :

```rust
let projects = session
    .call(|client| async move { client.list_projects().await })
    .await?;
```

L'appel part sur le runtime tokio avec un jeton d'accès valable. Le jeton est renouvelé s'il expire dans la minute, ou si l'API répond 401 (l'appel est alors rejoué une fois). Les renouvellements passent un par un. Si le renouvellement est refusé, la session passe à `SignedOut`.

Les tests de `services/` tournent sur un faux serveur HTTP (`wiremock`) et un stockage en mémoire : ni Google, ni l'API, ni le trousseau. Ceux de `session.rs` tournent en plus sur une boucle GLib, comme dans l'app. Un seul test écrit dans le vrai trousseau, et ne part qu'à la demande : `cargo test -- --ignored trousseau`.

Les tests de l'écran de connexion (`pages/onboarding/imp.rs`) et de l'onglet Tickets (`pages/project/tickets/imp.rs`) créent le vrai widget et lui donnent une session sur ce même faux serveur. Ils passent par `#[gtk::test]`, qui les fait tourner sur un seul fil, et ont besoin d'un écran. Leurs préférences sont en mémoire (`settings::in_memory`).

## Gabarits et style

`build.rs` produit tout ce qui est embarqué :

- Les gabarits **Blueprint** (`src/**/*.blp`) sont compilés en XML GTK par `blueprint-compiler`.
- Le schéma des préférences est compilé par `glib-compile-schemas`.
- Les tokens de [design-tokens.json](design-tokens.json) deviennent des variables CSS (`--accent`, `--space-12`…). Le thème clair est posé sur `:root`, la nuit spatiale dans `@media (prefers-color-scheme: dark)`. Chaque style de texte devient une classe `.t-<nom>` (`.t-page-title`, `.t-caption`…).
- Les durées sont aussi exposées en constantes Rust (`tokens::DURATION_THEME_MS`), pour les animations pilotées par le code.
- `style.css` est la concaténation de ces tokens, de `data/style/*.css` puis des CSS des widgets (`src/**/*.css`).

Conventions de style :

- L'espacement entre les enfants d'une boîte se règle en CSS avec `border-spacing`, pour qu'il vienne d'un token plutôt que du gabarit.
- Une taille fixe s'écrit `min-width` / `min-height` : GTK n'a ni `width` ni `height` en CSS.
- Exceptions aux tokens : les extrémités des dégradés des planètes de projet, qui ne sont décrites que dans le texte des tokens `project-*`, et les couleurs du bouton Google, fixées par sa charte.

## Pièges rencontrés

- **`hexpand` remonte aux parents.** Un libellé extensible rend extensibles tous ses conteneurs. Pour garder une largeur fixe (barre latérale, pilule de recherche), poser `hexpand: false` sur le conteneur.
- **Un libellé tronqué garde sa largeur naturelle.** Avec `ellipsize`, ajouter `max-width-chars: 1` quand c'est le parent qui doit fixer la largeur.
- **`:focus-visible` remonte aux parents.** Après une touche du clavier, GTK pose cet état sur l'élément actif et sur tous ses conteneurs. Un style de focus s'écrit donc `:focus:focus-visible`, sinon chaque conteneur a son anneau. Un champ fait exception : le focus est sur son texte, et l'anneau se dessine sur le champ avec `:focus-within` (`data/style/base.css`).
- **Un menu (`Popover`) est une autre surface.** Il ne peut pas flouter la fenêtre derrière lui (`backdrop-filter` ne voit que sa propre surface) et ne reprend pas la police de la fenêtre. `data/style/menu.css` lui donne un fond opaque et la police de l'app. Une surface flottante en vrai verre doit être dessinée dans la fenêtre, comme le toast ou une `Adw.Dialog`.
- **L'accent de libadwaita est celui du système.** Il colore la sélection de texte, le curseur et le contour des champs : `data/style/base.css` le remplace par l'accent de l'app.
- **Deux sources de glisser emboîtées partent ensemble.** `GtkDragSource` ne réclame pas le geste : un glisser commencé sur un sous-ticket démarrait aussi celui de sa carte, qui gardait sa classe `dragging` faute de recevoir `drag-end`. La source de la carte refuse donc le geste dans `prepare` quand il commence sur une ligne `.sub-ticket`, et la fin d'un glisser retire ses marques de toutes les lignes (`end_drag`).
- **Une place qui dépend de la largeur se calcule à l'allocation.** La frise des terminés pose ses barres et ses titres dans `size_allocate` (`ui/rail.rs`, `pages/project/timeline/row.rs`) : un widget de base de GTK ne place pas un enfant à une fraction de sa largeur. Le calcul des jours (`timeline/plan.rs`) et le choix du côté d'un titre (`row::place`) sont des fonctions pures, testées sans interface.
- **Masquer la zone défilante d'une vue vide laisse la fenêtre sans rendu.** Dans la frise, le message d'une période vide est donc dans la zone défilante, qui reste affichée.
- **Un glisser-déposer ne se teste pas sans souris.** Le geste est donc découpé : une fonction pure dit où tombe le pointeur (`landing_at`), une méthode applique le dépôt (`land`), et les tests appellent l'une et l'autre. Seul le branchement des contrôleurs GTK reste à essayer à la main.
- **Un texte modifié sur place déborde de sa place.** Le survol de `button.in-place` et le halo de `.in-place-field` (`data/style/in-place.css`) dépassent du texte : dans une zone défilante, qui rogne son contenu, il faut leur laisser cette marge (voir `infos_tab.css`).
- **Ne pas modifier un `TextBuffer` dans son signal `changed`.** L'insertion en cours garde un itérateur que la modification invalide (avertissement GTK). Le faire au prochain tour de boucle (`glib::idle_add_local_once`).
- **Le nom CSS d'un widget GTK n'est pas toujours son nom de classe.** `GtkCenterBox` s'appelle `box` en CSS : en cas de doute, lui donner une classe.

## À définir

- **Données chargées** : un service est un objet GObject qui expose son état en propriétés ([décision 0007](decisions/0007-session-et-appels-api.md)). Les projets et les tickets sont lus à l'affichage ([projets-et-tickets.md](projets-et-tickets.md#dans-le-code)). Reste à décider leur rafraîchissement en arrière-plan.
- **Tests** : les routes, la session, les services de données, l'écran de connexion et l'onglet Tickets sont testés (`cargo test`). Le glisser-déposer ne l'est pas. Reste à décider ce qui est testé pour les autres widgets, et comment vérifier les règles de dépendance entre dossiers.
