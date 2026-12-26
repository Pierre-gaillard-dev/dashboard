# 0001 — Direction artistique « verre spatial »

- Statut : Accepté

## Contexte

L'app desktop regroupe des fonctions lourdes (Kanban, projets, diagrammes, contenu du portfolio). L'objectif est une interface légère, où l'on ne se sent pas débordé. Plusieurs pistes ont été comparées sur un canevas de maquettes de la coque de l'app (navigation, compte, en-tête, palette) :

- **A, GNOME natif** : retenue comme structure.
- **B, éditorial chaleureux** : écartée, couleurs jugées peu lisibles.
- **C, minimal** : écartée, trop vide et sans contraste.

La variante A4 transpose en clair l'univers spatial et glassmorphism du portfolio. Le portfolio n'a servi que de source d'idées.

## Décision

On adopte A4, **« verre spatial »**, avec les choix suivants :

- Thème clair par défaut, thème sombre « nuit spatiale ». Changé le 26/12/2026 : par défaut, l'app suit le thème du système.
- Densité confortable.
- Barre latérale complète et palette Ctrl K.
- Accent violet (`#5B4BC4`).
- Lueurs moyennes et verre équilibré. Les surfaces flottantes (menu du compte, palette, toasts) sont plus limpides que les panneaux.
- Rayons doux.
- Icônes Phosphor regular.
- Décor équilibré : les grandes planètes sont réservées à l'Accueil.
- Typographie Montserrat pour les titres, Inter pour l'interface.

Les valeurs sont dans [design-tokens.json](../design-tokens.json) et décrites dans [design-system.md](../design-system.md).

## Conséquences

- Le toolkit de l'app doit offrir un vrai flou d'arrière-plan. C'est un critère du choix encore ouvert : une webview (Tauri, Electron) le permet directement, alors que GTK4/libadwaita le rend difficile. Tranché depuis par la [décision 0002](0002-gtk4-libadwaita-rust.md) : GTK 4.22 rend ce flou nativement.
- Le contraste a été vérifié sur le verre dans les deux thèmes. Toute nouvelle couleur doit passer la même vérification : texte à 4.5:1, contours et focus à 3:1.
- Le code de l'app doit lire `design-tokens.json`, ou un export généré depuis ce fichier, plutôt que recopier les valeurs.
