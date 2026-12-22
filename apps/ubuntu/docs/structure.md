# Organisation du code

> Structure **prévue** : l'app n'a pas encore de code. Elle sera ajustée à la création du projet Cargo.

## Arborescence

```
apps/ubuntu/
├── Cargo.toml
├── build.rs                      # Génère la CSS depuis les tokens, compile gabarits et ressources
├── data/                         # Tout ce qui n'est pas du code
│   ├── resources.gresource.xml   # Liste de ce qui est embarqué dans le binaire
│   ├── style/                    # tokens.css (généré) et styles de base
│   ├── fonts/                    # Montserrat, Inter
│   └── icons/                    # Phosphor regular
├── src/
│   ├── main.rs                   # Démarre l'application
│   ├── application.rs            # L'app : actions, raccourcis, thème
│   ├── window/                   # La fenêtre : coque + pile de pages
│   ├── ui/                       # Design system, sans métier
│   │   └── glass_panel/          # Un dossier par widget (voir plus bas)
│   ├── shell/                    # Barre latérale, en-tête, palette Ctrl K, menu du compte
│   ├── pages/                    # Un dossier par écran : accueil, tickets, activité…
│   ├── models/                   # Objets de données affichés (Ticket, Projet)
│   ├── services/                 # Session, synchronisation, stockage du jeton
│   └── api/                      # Client HTTP généré depuis le contrat OpenAPI
├── tests/
└── docs/
```

## Repères GTK

- **Application, fenêtre, arbre de widgets.** L'app crée une fenêtre, qui contient un arbre de widgets : des objets natifs qui restent en mémoire, pas une vue recalculée.
- **Un seul fil pour l'interface.** Tous les widgets vivent sur le fil de la boucle principale. Un appel réseau part ailleurs et son résultat revient sur ce fil.
- **Actions.** Une commande (« nouveau ticket », « aller aux tickets ») est une action nommée, déclarée sur l'app ou la fenêtre, à laquelle on attache un raccourci. La palette Ctrl K liste ces actions.
- **Ressources.** Gabarits, CSS, polices et icônes sont compilés dans le binaire.
- **Modèles de liste.** Une liste GTK n'affiche que des objets GObject : d'où le dossier `models/`.

## Découpage d'un widget

Chaque widget est une sous-classe GObject ([décision 0003](decisions/0003-widgets-gobject-sans-relm4.md)), dans son propre dossier :

| Fichier     | Contenu                                                                               |
| ----------- | ------------------------------------------------------------------------------------- |
| `mod.rs`    | Le type public (`glib::wrapper!`), son constructeur, ses méthodes et ses `connect_…`  |
| `imp.rs`    | L'implémentation : propriétés, signaux, liaison au gabarit, comportement              |
| `<nom>.blp` | Le gabarit : la structure du widget, en Blueprint                                     |
| `<nom>.css` | Le style du widget. Uniquement des variables issues des tokens, aucune valeur en dur. |

Nommage, pour un widget `ticket_card/` :

| Élément             | Nom                  | Pourquoi                                                    |
| ------------------- | -------------------- | ----------------------------------------------------------- |
| Type Rust           | `TicketCard`         |                                                             |
| Type GObject        | `OverkillTicketCard` | Les noms de types GObject sont globaux : préfixe `Overkill` |
| Nom CSS             | `ticket-card`        | Sélecteur du widget dans sa CSS                             |
| Méthode d'un signal | `connect_opened`     | Seul endroit où le nom du signal apparaît en chaîne         |

## Couches

| Dossier                     | Rôle                                                                                             | Peut utiliser                 |
| --------------------------- | ------------------------------------------------------------------------------------------------ | ----------------------------- |
| `ui/`                       | Composants du [design system](design-system.md#composants) : GlassPanel, Button, Badge, NavItem… | GTK et libadwaita seulement   |
| `shell/`                    | La coque commune à tous les écrans                                                               | `ui/`, `models/`, `services/` |
| `pages/`                    | Un écran par dossier, avec les widgets qui lui sont propres                                      | `ui/`, `models/`, `services/` |
| `models/`                   | Objets de données GObject, pour les listes et les liaisons de propriétés                         | rien d'interne                |
| `services/`                 | Session, synchronisation, jeton. Convertit les types de l'API en `models/`                       | `api/`, `models/`             |
| `api/`                      | Client HTTP et types générés depuis `packages/shared/openapi.yaml`                               | rien d'interne                |
| `application.rs`, `window/` | Assemblent le tout                                                                               | tout                          |

Règles (pas encore vérifiées par un outil) :

- `ui/` ne connaît ni le métier ni l'API : un composant du design system reçoit des valeurs, pas un ticket.
- Un widget n'appelle jamais `api/` directement : il passe par `services/`.
- Les types générés de l'API ne sortent pas de `services/` : les widgets ne voient que `models/`.

## Gabarits et style

- Les gabarits sont écrits en **Blueprint** (`.blp`), compilés en XML GTK à la compilation par `blueprint-compiler`, puis embarqués dans les ressources.
- `data/style/tokens.css` est généré depuis [design-tokens.json](design-tokens.json) ; il n'est pas modifié à la main.
- La CSS d'un widget vit à côté de lui. Toutes les CSS sont embarquées et chargées au démarrage.

## À définir

- **État de l'app** : comment `services/` prévient les widgets d'un changement (session, tickets chargés, synchronisation).
- **Identifiant de l'app**, qui sert de préfixe aux ressources.
- **Tests** : ce qui est testé, et comment vérifier les règles de dépendance entre dossiers.
