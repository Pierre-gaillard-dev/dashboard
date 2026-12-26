# 0004 — Navigation par actions, préférences dans GSettings

- Statut : Accepté. Précise la [décision 0003](0003-widgets-gobject-sans-relm4.md).

## Contexte

La coque doit changer de page, se replier et retenir ses réglages d'un lancement à l'autre. GTK et GLib fournissent déjà ces mécanismes : les **actions** (`GAction`), que les boutons, les raccourcis et les menus déclenchent par leur nom, et **GSettings**, le stockage de préférences de GNOME (dconf), décrit par un schéma typé.

## Décision

- **Une route par page**, écrite comme un chemin (`projects`, `project/<id>`) et décrite par l'énumération `Route` ([src/navigation.rs](../../src/navigation.rs)).
- **Une seule action de navigation**, `win.navigate('<route>')`. Son état est la route affichée. La fenêtre garde une page par route dans un `GtkStack`.
- **Les préférences sont des clés GSettings**, décrites dans `data/dev.overkill.Dashboard.gschema.xml`. Une préférence s'expose en action avec `create_action` et se lie à une propriété de widget avec `bind` : aucun code ne recopie sa valeur.
- Le schéma est **embarqué dans le binaire** et copié dans le cache de l'utilisateur au démarrage, tant que l'app n'est pas installée sur le système.

## Conséquences

- Un bouton, un raccourci ou la future palette Ctrl K naviguent de la même façon : en citant l'action et sa route.
- Une action qui n'existe pas encore rend son bouton inactif. C'est voulu : un bouton de la coque s'active le jour où sa fonction est écrite.
- Les préférences sont propres au poste. Un réglage à partager entre appareils passera par l'API, pas par GSettings.
- Il n'y a pas d'historique de navigation (précédent, suivant). À ajouter dans la fenêtre si un écran en a besoin.
- La compilation demande `glib-compile-schemas` (paquet `libglib2.0-bin`, installé avec GTK).
