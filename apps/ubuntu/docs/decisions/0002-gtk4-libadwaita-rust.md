# 0002 — GTK 4, libadwaita et Rust

- Statut : Accepté. Tranche le choix du toolkit laissé ouvert par la [décision 0001](0001-direction-artistique-verre-spatial.md).

## Contexte

L'app doit être **vraiment native** : pas de webview (Tauri, Electron). Or la direction artistique repose sur un vrai flou d'arrière-plan, et c'était le seul critère qui poussait vers une webview.

Un essai du 22/12/2026 lève ce critère. Sur Ubuntu 26.04 (GTK 4.22.4, libadwaita 1.9.1, rendu Vulkan), GTK accepte `backdrop-filter: blur(16px) saturate(1.7)` dans sa CSS et le rend avec le dégradé, la bordure, le reflet, l'ombre et le rayon des tokens :

![Deux panneaux posés sur des rayures et du texte : à gauche le verre avec flou d'arrière-plan, à droite le même panneau sans flou](../images/essai-verre-gtk.png)

_À gauche `backdrop-filter`, à droite le même panneau sans flou. Rendu par GTK, sans webview._

Alternatives écartées :

- **Flutter, Qt Quick** : le flou y est simple, mais ils dessinent leurs propres widgets au lieu de ceux de GNOME.
- **Compose Multiplatform** : aurait permis de partager l'interface avec `apps/kotlin`, mais tourne sur une JVM, sans intégration à GNOME.
- **GJS + TypeScript** : même toolkit et même CSS, avec un outillage (tests, débogage) plus faible que celui de Rust.

## Décision

- **Toolkit** : GTK 4 (4.22 au minimum) et libadwaita (1.9 au minimum). libadwaita sert au comportement (thème clair, nuit ou système, animations, points de rupture) ; l'habillage est entièrement notre CSS.
- **Langage** : Rust, avec les bindings `gtk4-rs` et `libadwaita-rs`.
- **Style** : la CSS de GTK, son langage de style depuis GTK 3. Ce n'est pas un moteur web : GTK l'interprète lui-même, sans navigateur ni JavaScript. Elle est **générée à la compilation** depuis [design-tokens.json](../design-tokens.json) ; l'app ne lit pas le JSON à l'exécution.
- **Build** : Cargo, hors du workspace pnpm ([ADR 0001 du monorepo](../../../../docs/decisions/0001-monorepo-hybride.md)).

## Conséquences

- L'app exige GTK 4.22, donc **Ubuntu 26.04 ou plus récent**.
- Seul le sous-ensemble de CSS que GTK comprend est disponible. Une règle des maquettes HTML ne se reporte pas forcément telle quelle.
- Le coût du flou a été mesuré le 22/12/2026 sur le squelette de l'app (fenêtre de 1280×800, deux panneaux, sept cartes et deux pilules en verre) : environ 5 ms par rendu avec les flous, contre 2,6 ms sans, relecture de l'image comprise. C'est compatible avec 60 images par seconde sur le poste de développement ; ce n'est pas mesuré en plein écran ni sur une autre machine. Repli prévu si besoin : retirer le flou des cartes, qui reposent déjà sur un panneau flou, puis le repli sans flou du [design system](../design-system.md#contrainte-technique).
- Les surfaces flottantes (palette Ctrl K, menu du compte, toasts) devront sans doute être des widgets superposés dans la fenêtre plutôt que des `GtkPopover` : un popover est une surface séparée, qui ne voit pas le contenu à flouter. À confirmer par un essai.
- Le poste de développement a besoin de la chaîne Rust et des paquets de développement de GTK et libadwaita.
- Restent à définir : voir [stack.md](../stack.md#à-définir).
