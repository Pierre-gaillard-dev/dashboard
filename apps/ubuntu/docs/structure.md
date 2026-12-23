# Organisation du code

> La coque (fenêtre, barre latérale, en-tête, navigation, préférences) fonctionne. Les pages sont statiques ou en attente. Le client de l'API est généré dans `api/`, mais rien ne l'appelle encore : `services/` reste à créer.

## Arborescence

```
apps/ubuntu/
├── Cargo.toml
├── openapi-to-rust.toml          # Configuration de la génération du client de l'API
├── build.rs                      # Génère la CSS depuis les tokens, compile gabarits et ressources
├── data/                         # Tout ce qui n'est pas du code
│   ├── resources.gresource.xml   # Liste de ce qui est embarqué dans le binaire
│   ├── dev.overkill.Dashboard.gschema.xml  # Schéma des préférences
│   ├── style/                    # Styles partagés : base, verre, boutons, contrôles, badges, pastilles, pages
│   ├── icons/                    # Phosphor regular et logo
│   └── fonts/                    # Montserrat et Inter, avec leur licence
├── src/
│   ├── main.rs                   # Enregistre les ressources, démarre l'application
│   ├── config.rs                 # Identifiant de l'app
│   ├── application.rs            # L'app : actions, raccourcis, thème, préférences
│   ├── settings.rs               # Charge les préférences (GSettings)
│   ├── navigation.rs             # Les routes de l'app
│   ├── tokens.rs                 # Les tokens dont le code a besoin (durées), générés au build
│   ├── demo.rs                   # Données de démonstration, en attendant l'API
│   ├── fonts.rs                  # Déclare les polices embarquées à Pango
│   ├── dev.rs                    # Outils de développement (builds de debug seulement)
│   ├── window/                   # La fenêtre : coque, pile des pages, navigation
│   ├── ui/                       # Design system, sans métier
│   │   └── nav_item/             # Un dossier par widget (voir plus bas)
│   ├── shell/                    # Barre latérale, en-tête ; plus tard palette Ctrl K, menu du compte
│   ├── pages/                    # Un dossier par écran : tickets, settings, placeholder (page d'attente)
│   ├── models/                   # Objets de données affichés : Project, plus tard Ticket
│   ├── services/                 # (à venir) Session, synchronisation, stockage du jeton
│   └── api/                      # Client HTTP généré depuis le contrat OpenAPI : ne pas modifier
└── docs/
```

## Repères GTK

- **Application, fenêtre, arbre de widgets.** L'app crée une fenêtre, qui contient un arbre de widgets : des objets natifs qui restent en mémoire, pas une vue recalculée.
- **Un seul fil pour l'interface.** Tous les widgets vivent sur le fil de la boucle principale. Un appel réseau part ailleurs et son résultat revient sur ce fil.
- **Actions.** Une commande (« nouveau ticket », « aller aux tickets ») est une action nommée, déclarée sur l'app ou la fenêtre, à laquelle on attache un raccourci. La palette Ctrl K listera ces actions. Voir [Actions de la coque](#actions-de-la-coque).
- **Ressources.** Gabarits, CSS, polices et icônes sont compilés dans le binaire, sous le chemin `/dev/overkill/Dashboard`. libadwaita charge de lui-même `style.css` et GTK le dossier `icons/` qui s'y trouvent.
- **Modèles de liste.** Une liste GTK n'affiche que des objets GObject : d'où le dossier `models/`.
- **Préférences.** GSettings garde des clés typées, décrites par un schéma. Une clé se lie à une propriété de widget ou s'expose en action, sans code intermédiaire.

## Navigation et préférences

Décrites par la [décision 0004](decisions/0004-navigation-par-actions-preferences-gsettings.md).

- Une **route** ([navigation.rs](../src/navigation.rs)) s'écrit comme un chemin : `home`, `tickets`, `activity`, `diagrams`, `portfolio`, `settings`, `project/<id>`.
- La fenêtre garde **une page par route** dans un `GtkStack`. Tous les projets partagent la même page.
- Afficher une route met à jour la pile, le fil d'Ariane de l'en-tête et l'entrée surlignée de la barre latérale. Une route vers un projet inconnu est ignorée.

### Changement de thème

Le thème change en fondu, sur la durée `duration-theme`. Juste avant le changement, la fenêtre rend son image dans l'ancien thème, la pose par-dessus son contenu et la fait disparaître (`Window::fade_from_current_look`).

Une transition CSS sur les couleurs ne suffit pas : libadwaita suspend les transitions CSS pendant un changement de thème.

Limites : le fondu ne joue pas sous « réduire les animations », ni quand c'est Ubuntu qui change de thème alors que l'app est réglée sur « Système ».

### Actions de la coque

| Action                        | Effet                                                  | Raccourci                |
| ----------------------------- | ------------------------------------------------------ | ------------------------ |
| `win.navigate('<route>')`     | Affiche une page. Son état est la route affichée       | `Ctrl ,` pour `settings` |
| `win.sidebar-collapsed`       | Replie la barre latérale en rail d'icônes (préférence) | `F9`                     |
| `win.projects-expanded`       | Déplie la section Projets (préférence)                 |                          |
| `app.color-scheme('<thème>')` | `clair`, `nuit` ou `systeme` (préférence)              |                          |
| `app.quit`                    | Ferme les fenêtres, ce qui enregistre leur taille      | `Ctrl Q`                 |

Les gabarits citent aussi `win.new`, `win.new-ticket`, `win.open-palette` et `win.show-notifications`, qui n'existent pas encore : leurs boutons restent inactifs jusque-là.

### Ajouter une page

1. Créer son dossier dans `pages/` et l'inscrire dans `pages/mod.rs` et `data/resources.gresource.xml`.
2. Poser les classes `glass-panel` et `page` sur sa racine ([page.css](../data/style/page.css)).
3. Dans `Window::add_pages`, l'ajouter à la pile sous le nom de sa route, à la place de la page d'attente.

Pour une nouvelle route, ajouter aussi une variante à `Route` et une entrée `NavItem` dans le gabarit de la barre latérale.

### Ajouter une préférence

1. Déclarer la clé dans `data/dev.overkill.Dashboard.gschema.xml`.
2. La lier à une propriété (`settings.bind`) ou l'exposer en action (`settings.create_action`).
3. Poser son contrôle dans la page Paramètres, relié à l'action par `action-name`.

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
- Exception aux tokens : les extrémités des dégradés des planètes de projet, qui ne sont décrites que dans le texte des tokens `project-*`.

## Pièges rencontrés

- **`hexpand` remonte aux parents.** Un libellé extensible rend extensibles tous ses conteneurs. Pour garder une largeur fixe (barre latérale, pilule de recherche), poser `hexpand: false` sur le conteneur.
- **Un libellé tronqué garde sa largeur naturelle.** Avec `ellipsize`, ajouter `max-width-chars: 1` quand c'est le parent qui doit fixer la largeur.
- **Le nom CSS d'un widget GTK n'est pas toujours son nom de classe.** `GtkCenterBox` s'appelle `box` en CSS : en cas de doute, lui donner une classe.

## À définir

- **État des données** : comment `services/` prévient les widgets d'un changement (session, tickets chargés, synchronisation). L'état de la coque, lui, est réglé : actions et préférences.
- **Tests** : seules les routes ont des tests unitaires (`cargo test`). Reste à décider ce qui est testé côté widgets, et comment vérifier les règles de dépendance entre dossiers.
