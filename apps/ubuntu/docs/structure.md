# Organisation du code

> La coque (fenêtre, barre latérale, en-tête) et une page Tickets statique existent. Les dossiers `models/`, `services/` et `api/` sont prévus mais pas encore créés.

## Arborescence

```
apps/ubuntu/
├── Cargo.toml
├── build.rs                      # Génère la CSS depuis les tokens, compile gabarits et ressources
├── data/                         # Tout ce qui n'est pas du code
│   ├── resources.gresource.xml   # Liste de ce qui est embarqué dans le binaire
│   ├── style/                    # Styles partagés : base, verre, boutons, badges, pastilles
│   ├── icons/                    # Phosphor regular et logo
│   └── fonts/                    # Montserrat et Inter, avec leur licence
├── src/
│   ├── main.rs                   # Enregistre les ressources, démarre l'application
│   ├── config.rs                 # Identifiant de l'app
│   ├── application.rs            # L'app : actions, raccourcis, thème
│   ├── fonts.rs                  # Déclare les polices embarquées à Pango
│   ├── dev.rs                    # Outils de développement (builds de debug seulement)
│   ├── window/                   # La fenêtre : coque + page affichée
│   ├── ui/                       # Design system, sans métier
│   │   └── nav_item/             # Un dossier par widget (voir plus bas)
│   ├── shell/                    # Barre latérale, en-tête ; plus tard palette Ctrl K, menu du compte
│   ├── pages/                    # Un dossier par écran : tickets, plus tard accueil, activité…
│   ├── models/                   # (à venir) Objets de données affichés (Ticket, Projet)
│   ├── services/                 # (à venir) Session, synchronisation, stockage du jeton
│   └── api/                      # (à venir) Client HTTP généré depuis le contrat OpenAPI
└── docs/
```

## Repères GTK

- **Application, fenêtre, arbre de widgets.** L'app crée une fenêtre, qui contient un arbre de widgets : des objets natifs qui restent en mémoire, pas une vue recalculée.
- **Un seul fil pour l'interface.** Tous les widgets vivent sur le fil de la boucle principale. Un appel réseau part ailleurs et son résultat revient sur ce fil.
- **Actions.** Une commande (« nouveau ticket », « aller aux tickets ») est une action nommée, déclarée sur l'app ou la fenêtre, à laquelle on attache un raccourci. La palette Ctrl K listera ces actions. Aujourd'hui : `app.quit` (Ctrl Q) et `app.color-scheme` (`clair`, `nuit`, `systeme`).
- **Ressources.** Gabarits, CSS, polices et icônes sont compilés dans le binaire, sous le chemin `/dev/overkill/Dashboard`. libadwaita charge de lui-même `style.css` et GTK le dossier `icons/` qui s'y trouvent.
- **Modèles de liste.** Une liste GTK n'affiche que des objets GObject : d'où le futur dossier `models/`.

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

## Gabarits et style

`build.rs` produit tout ce qui est embarqué :

- Les gabarits **Blueprint** (`src/**/*.blp`) sont compilés en XML GTK par `blueprint-compiler`.
- Les tokens de [design-tokens.json](design-tokens.json) deviennent des variables CSS (`--accent`, `--space-12`…). Le thème clair est posé sur `:root`, la nuit spatiale dans `@media (prefers-color-scheme: dark)`. Chaque style de texte devient une classe `.t-<nom>` (`.t-page-title`, `.t-caption`…).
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

- **État de l'app** : comment `services/` prévient les widgets d'un changement (session, tickets chargés, synchronisation).
- **Tests** : ce qui est testé, et comment vérifier les règles de dépendance entre dossiers.
