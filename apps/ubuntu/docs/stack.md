# Stack technique de l'app Ubuntu

| Besoin            | Choix                                                                                         | Notes                                                                                                                                                       |
| ----------------- | --------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Toolkit           | **GTK 4** (≥ 4.22) + **libadwaita** (≥ 1.9)                                                   | [Décision 0002](decisions/0002-gtk4-libadwaita-rust.md). Ubuntu 26.04 au minimum                                                                            |
| Langage           | **Rust**, bindings **`gtk4-rs`** et **`libadwaita-rs`**                                       | `gtk4` 0.11, `libadwaita` 0.9, Rust édition 2024 (testé avec rustc 1.100)                                                                                   |
| Composants        | Sous-classes **GObject** avec gabarits composites, sans Relm4                                 | [Décision 0003](decisions/0003-widgets-gobject-sans-relm4.md)                                                                                               |
| Gabarits          | **Blueprint** (`.blp`), compilé en XML GTK par `blueprint-compiler`                           | [structure.md](structure.md#gabarits-et-style). Paquet `blueprint-compiler` d'Ubuntu                                                                        |
| Style             | **CSS GTK**, générée à la compilation depuis `design-tokens.json`                             | [design-system.md](design-system.md). Le flou des verres est la propriété `backdrop-filter`                                                                 |
| Thèmes            | `AdwStyleManager` : clair, nuit ou thème du système                                           | Le changement se fait en fondu ([structure.md](structure.md#changement-de-thème))                                                                           |
| Navigation        | Une action `win.navigate` et un `GtkStack`, une page par route                                | [Décision 0004](decisions/0004-navigation-par-actions-preferences-gsettings.md)                                                                             |
| Préférences       | **GSettings**, schéma embarqué dans le binaire                                                | Thème, barre latérale, taille de la fenêtre. Propres au poste                                                                                               |
| Client de l'API   | Généré par **openapi-to-rust** depuis `packages/shared/openapi.yaml`, commité dans `src/api/` | [Décision 0005](decisions/0005-client-api-openapi-to-rust.md). HTTP par `reqwest` (TLS `rustls`)                                                            |
| Appels réseau     | Runtime **tokio** dans ses propres fils ; les résultats reviennent sur le fil de l'interface  | [Décision 0007](decisions/0007-session-et-appels-api.md), [structure](structure.md#session-et-appels-à-lapi)                                                |
| Session           | Connexion Google par le navigateur, jeton de renouvellement dans le **trousseau** (`oo7`)     | [Décision 0007](decisions/0007-session-et-appels-api.md). L'écran de connexion reste à coder                                                                |
| Fenêtre           | Décorations dessinées par l'app (`GtkWindowHandle`, `GtkWindowControls`)                      | En-tête sans barre de titre ; déplacement, redimensionnement et tuilage restent gérés par GNOME                                                             |
| Polices et icônes | Montserrat, Inter et Phosphor **embarqués** dans le binaire (ressources)                      | Rien à installer sur le système. Les polices sont copiées dans le cache de l'utilisateur au démarrage, car Pango ne charge une police que depuis un fichier |
| Markdown          | Lu par **pulldown-cmark**, affiché avec des widgets GTK                                       | [Décision 0008](decisions/0008-rendu-du-markdown.md). Sert à l'aperçu d'un bloc de portfolio et à la description d'un ticket                                |
| Build             | **Cargo**                                                                                     | Hors du workspace pnpm                                                                                                                                      |

## À définir

- **Menu du compte** : la déconnexion existe en action (`app.sign-out`), sans bouton.
- **Tickets chargés et synchronisation** : la session est décidée, pas encore le chargement et le rafraîchissement des données.
- **Écran Diagrammes** : `apps/diagram` est une app web. L'embarquer dans une vue WebKitGTK ou ouvrir le navigateur.
- **Tests, packaging et distribution** (`.deb`, Flatpak).
