# apps/ubuntu — App native Ubuntu

Interface native principale (dashboard + Kanban) sur poste Ubuntu.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- **GTK 4 + libadwaita, en Rust** ([stack](docs/stack.md)). Pas de webview.
- Build avec **Cargo**, **hors du workspace pnpm**.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Connexion Google par le navigateur, jeton de renouvellement gardé dans le trousseau du système ([décision 0007](docs/decisions/0007-session-et-appels-api.md)).

## Lancer l'app

Prérequis (Ubuntu 26.04) : `rustup`, `build-essential`, `libgtk-4-dev`, `libadwaita-1-dev`, `blueprint-compiler` (`glib-compile-schemas` vient avec GTK).

```bash
cargo run
```

La connexion Google a besoin d'un client OAuth « Application de bureau » ([google-oauth](../../docs/development/google-oauth.md)). Ses identifiants sont lus **à la compilation** dans `.env`, ignoré par git :

```bash
cp .env.example .env
```

Sans eux, l'app se lance mais ne peut pas se connecter. Au lancement, la variable `OVERKILL_API_URL` change l'API visée (par défaut `http://localhost:3000` en debug).

Raccourcis : `F9` replie la barre latérale, `Ctrl ,` ouvre les paramètres, `Ctrl Q` quitte.

En build de debug, dix variables d'environnement aident à vérifier l'app ([src/dev.rs](src/dev.rs)) :

| Variable                                                             | Effet                                                                                                                                                                                                                                                                                                          |
| -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `OVERKILL_THEME=nuit`                                                | Thème de cette session (`clair`, `nuit`, `systeme`), sans toucher à la préférence                                                                                                                                                                                                                              |
| `OVERKILL_ACTIVATE=win.navigate::projects,win.sidebar-collapsed@900` | Actions déclenchées au démarrage. `@900` retarde une action de 900 ms. L'action d'un écran s'écrit avec son préfixe (`project.tab::infos`, `tickets.finish::<id>`). `menu::Changer de projet` ouvre le menu qui porte cette infobulle, ou ce libellé s'il n'en a pas, capturé à part dans `<capture>-menu.png` |
| `OVERKILL_ONBOARDING=app`                                            | Ouvre l'app sans compte Google. Avec le nom d'une étape (`attente`, `refus`…), fige l'écran de connexion sur elle ([connexion.md](docs/connexion.md#dans-le-code))                                                                                                                                             |
| `OVERKILL_REFRESH_TOKEN=<jeton>`                                     | La session part de ce jeton de renouvellement et vit en mémoire, sans lire ni écrire le trousseau                                                                                                                                                                                                              |
| `OVERKILL_TRACE_SESSION=1`                                           | Écrit chaque changement de la session (état, échec) sur la sortie d'erreur                                                                                                                                                                                                                                     |
| `OVERKILL_NO_BLUR=1`                                                 | Retire tous les flous, pour comparer le coût du rendu                                                                                                                                                                                                                                                          |
| `OVERKILL_SCREENSHOT=/chemin.png`                                    | Rend la fenêtre dans un PNG, affiche le temps moyen d'un rendu, quitte. Ne réveille pas une instance déjà ouverte, et ne touche pas au trousseau                                                                                                                                                               |
| `OVERKILL_SCREENSHOT_AT=3000`                                        | Moment de la capture, en millisecondes (1200 par défaut). À repousser quand l'écran attend une réponse de l'API                                                                                                                                                                                                |
| `OVERKILL_SIZE=960x600`                                              | Taille de la fenêtre pour cette session                                                                                                                                                                                                                                                                        |
| `OVERKILL_FOCUS_VISIBLE=1`                                           | Montre l'anneau de focus sur la capture, comme après la touche Tab                                                                                                                                                                                                                                             |

Pour essayer sans modifier ses propres préférences : `GSETTINGS_BACKEND=memory cargo run`.

Avant de rendre la main : `cargo fmt`, `cargo clippy`, `cargo test` et `blueprint-compiler format src`.

### Client de l'API

`src/api/` est généré depuis le contrat OpenAPI, et commité : compiler l'app ne demande rien de plus. Pour le régénérer après une modification du contrat, installer l'outil une fois :

```bash
cargo install --locked openapi-to-rust@0.26.0
```

Puis, depuis `apps/ubuntu` :

```bash
openapi-to-rust generate
```

`openapi-to-rust generate --check` échoue si `src/api/` n'est plus à jour. Détails : [structure.md](docs/structure.md#client-de-lapi).

## État

La coque fonctionne : navigation entre les pages, barre latérale repliable, fenêtre Paramètres et menu du compte, préférences retenues d'un lancement à l'autre.

La session fonctionne : connexion Google, reprise au démarrage, renouvellement du jeton, appels authentifiés ([structure](docs/structure.md#session-et-appels-à-lapi)). Tant que personne n'est connecté, la fenêtre montre la bienvenue puis la connexion ([connexion.md](docs/connexion.md)). La déconnexion n'a pas encore de bouton.

Les écrans d'un projet lisent et modifient les données de l'API : liste des projets, onglets Infos, Tickets et Diagrammes, tickets terminés et archivés ([projets-et-tickets.md](docs/projets-et-tickets.md#dans-le-code)). L'accueil résume les tickets de tous les projets ([accueil.md](docs/accueil.md#dans-le-code)). Le nom du compte est celui que l'API a gardé à la connexion Google (`GET /v1/auth/me`). La recherche Ctrl K trouve un ticket, un projet ou une action depuis toutes les pages ([recherche.md](docs/recherche.md#dans-le-code)).

## Documentation

| Page                                                      | Contenu                                                                                            |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [stack.md](docs/stack.md)                                 | Toolkit, langage, style, build, et ce qui reste à définir                                          |
| [structure.md](docs/structure.md)                         | Arborescence, découpage d'un widget, couches, style et repères GTK                                 |
| [design-system.md](docs/design-system.md)                 | Direction artistique « verre spatial » : fenêtre, thèmes, tokens, états et composants              |
| [projets-et-tickets.md](docs/projets-et-tickets.md)       | Écrans d'un projet : navigation, onglet Tickets, tickets terminés et archivés                      |
| [accueil.md](docs/accueil.md)                             | Page Accueil : chiffres, système des projets, courbe des tickets terminés (maquette)               |
| [recherche.md](docs/recherche.md)                         | Recherche Ctrl K : résultats, aperçu, actions (maquette)                                           |
| [chargement-et-erreurs.md](docs/chargement-et-erreurs.md) | Première lecture, connexion perdue, action refusée (maquette)                                      |
| [parametres.md](docs/parametres.md)                       | Fenêtre Paramètres, appareils connectés, menu du compte (maquette)                                 |
| [connexion.md](docs/connexion.md)                         | Écrans de bienvenue et de connexion : parcours, textes, erreurs                                    |
| [distribution.md](docs/distribution.md)                   | Paquet `.deb`, dépôt apt, publication à chaque push, mise en place                                 |
| [design-tokens.json](docs/design-tokens.json)             | Les tokens (couleurs clair et nuit, typographie, espacements, rayons, ombres, flous), qui font foi |
| [decisions/](docs/decisions/README.md)                    | Décisions propres à l'app                                                                          |

## À définir

Menu du compte, chargement des données, écran Diagrammes, tests en CI : voir [stack.md](docs/stack.md#à-définir).
