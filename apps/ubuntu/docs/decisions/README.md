# Décisions de l'app Ubuntu

Les décisions propres à `apps/ubuntu`. Les décisions transverses sont dans [docs/decisions/](../../../../docs/decisions/README.md).

| #                                                            | Décision                                               | Statut                                   |
| ------------------------------------------------------------ | ------------------------------------------------------ | ---------------------------------------- |
| [0001](0001-direction-artistique-verre-spatial.md)           | Direction artistique « verre spatial »                 | Accepté                                  |
| [0002](0002-gtk4-libadwaita-rust.md)                         | GTK 4, libadwaita et Rust                              | Accepté                                  |
| [0003](0003-widgets-gobject-sans-relm4.md)                   | Widgets en sous-classes GObject, sans Relm4            | Accepté                                  |
| [0004](0004-navigation-par-actions-preferences-gsettings.md) | Navigation par actions, préférences dans GSettings     | Accepté                                  |
| [0005](0005-client-api-openapi-to-rust.md)                   | Client de l'API généré par openapi-to-rust             | Accepté                                  |
| [0006](0006-navigation-par-projet.md)                        | Navigation par projet                                  | Accepté                                  |
| [0007](0007-session-et-appels-api.md)                        | Session et appels à l'API                              | Accepté                                  |
| [0008](0008-rendu-du-markdown.md)                            | Markdown lu par pulldown-cmark, affiché en widgets GTK | Accepté                                  |
| [0009](0009-distribution-par-depot-apt.md)                   | Distribution par un dépôt apt, construit en CI         | Accepté (publication remplacée par 0010) |
| [0010](0010-depot-apt-en-image-dans-le-compose.md)           | Dépôt apt publié en image, servi par le compose        | Accepté                                  |
