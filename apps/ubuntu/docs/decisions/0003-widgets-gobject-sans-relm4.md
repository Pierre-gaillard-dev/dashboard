# 0003 — Widgets en sous-classes GObject, sans Relm4

- Statut : Accepté. Précise la [décision 0002](0002-gtk4-libadwaita-rust.md).

## Contexte

Avec `gtk4-rs`, il y a deux façons d'écrire les composants de l'interface :

- **Sous-classes GObject** : chaque composant est un nouveau type de widget GTK. C'est le modèle de GTK lui-même, celui de sa documentation et des apps GNOME. Il demande plus de code de plomberie par widget, et les signaux sont désignés par leur nom, vérifié à l'exécution.
- **Relm4** : une surcouche où un composant a un état, des messages typés et une vue déclarative. Moins de code, mais une dépendance de plus, portée par une petite communauté, dont la compatibilité avec les bindings GTK 4.22 n'a pas été vérifiée. Un composant Relm4 n'est pas un type de widget : il ne s'utilise pas dans un gabarit.

Les deux ont été comparés sur une même carte de ticket.

## Décision

- Chaque composant est une **sous-classe GObject** (module `imp`, `glib::wrapper!`).
- Sa structure est décrite dans un **gabarit composite**, embarqué dans les ressources de l'app.
- Son état est exposé en **propriétés GObject** ; ses événements sont des **signaux**.
- Relm4 n'est pas utilisé.

## Conséquences

- Plus de code par widget qu'avec Relm4.
- Un nom de signal erroné n'est détecté qu'à l'exécution. Pour limiter le risque, chaque widget expose une méthode `connect_…` typée par signal, et le reste du code n'utilise que celle-ci.
- Les composants sont de vrais widgets : réutilisables dans d'autres gabarits, visibles sous leur nom dans l'inspecteur GTK, ciblables en CSS par leur nom.
- GObject n'impose aucune organisation de l'état de l'app (session, tickets chargés, synchronisation). Elle reste à définir : voir [structure.md](../structure.md#à-définir), qui décrit aussi l'arborescence et le format des gabarits (Blueprint).
