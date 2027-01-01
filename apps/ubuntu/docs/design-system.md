# Design system de l'app desktop

Direction artistique **« verre spatial »** de l'app Ubuntu, figée le 21/12/2026 ([décision 0001](decisions/0001-direction-artistique-verre-spatial.md)). Les valeurs ci-dessous sont celles de [design-tokens.json](design-tokens.json), qui fait foi : le code de l'app devra lire ce fichier (ou un export généré depuis lui) plutôt que recopier des valeurs.

Référence visuelle (artefacts privés) : le [design system](https://claude.ai/artifact/3DAXMhNDzEhHDA5LNSvZXK) avec les aperçus de chaque composant, et le [canevas des pistes](https://claude.ai/artifact/Wmv3VyLGPRLLebF2PrC7yB) qui garde l'historique des choix.

## Écrans

La fenêtre assemblée avec les tokens et composants ci-dessous. Le contenu de l'accueil est décrit dans [accueil.md](accueil.md), celui des écrans de projet dans [projets-et-tickets.md](projets-et-tickets.md), celui des réglages et du compte dans [parametres.md](parametres.md), celui de la bienvenue et de la connexion dans [connexion.md](connexion.md).

![Onglet Tickets d'un projet en thème clair : barre latérale en verre, en-tête avec recherche et bouton « + Ticket », liste des tickets et détail](images/ecran-tickets-clair.png)

_Tickets, thème clair._

![Le même écran en nuit spatiale : fond sombre étoilé, verre transparent, accent violet éclairci](images/ecran-tickets-nuit.png)

_Tickets, nuit spatiale._

![Palette Ctrl K ouverte au-dessus de l'onglet Tickets : résultats groupés à gauche, aperçu du ticket choisi à droite](images/ecran-palette.png)

_Palette Ctrl K ouverte, saisie en cours ([recherche.md](recherche.md))._

![Menu du compte ouvert au-dessus du bloc compte, sur l'accueil en nuit spatiale](images/ecran-compte-nuit.png)

_Menu du compte, nuit spatiale ([parametres.md](parametres.md#menu-du-compte))._

## Principes

- **Légèreté.** L'interface doit rester calme malgré des fonctions complexes : une action primaire par vue, densité confortable, décor discret.
- **Le verre porte la hiérarchie.** Fond, panneau, carte, flottant : chaque niveau est plus près de l'œil. Les surfaces flottantes (menu du compte, toasts) sont plus limpides que les panneaux.
- **Le violet signale** l'action, la sélection et le focus, jamais la décoration.
- **Clavier d'abord** : Ctrl K ouvre tout, chaque élément interactif a un focus visible.

## Fenêtre

- Fond : `ground` + lueur `glow-violet` en haut à gauche (ellipse 900×620 px centrée à 6 % / −6 %, transparente à 62 %) + lueur `glow-teal` en bas à droite (820×620 px à 104 % / 108 %, 60 %). En nuit spatiale, un champ d'étoiles discret.
- Barre latérale en verre (`sidebar-width`) : logo et nom « Overkill », Accueil, Projets, Assistant (« Bientôt »), Paramètres, bloc compte avec l'état de synchronisation. Tickets et diagrammes sont dans chaque projet ([décision 0006](decisions/0006-navigation-par-projet.md)).
- En-tête (`header-height`, sans fond) : fil d'Ariane, pilule de recherche qui ouvre la palette, bouton primaire selon la page (« + Ticket », « + Diagramme »), contrôles de fenêtre.
- Contenu : une grande carte en verre (eyebrow, titre de page, description). Marge `space-10` autour des panneaux.
- Raccourcis : Ctrl K (palette), N (nouveau ticket), G puis A (accueil), G puis P (projets), Ctrl , (paramètres), Ctrl ? (raccourcis), F9 (replier la barre latérale), Échap (fermer).

## Thèmes

Deux thèmes, `clair` et `nuit` (« nuit spatiale »). Par défaut, l'app suit celui du système (`systeme`) ; la [fenêtre Paramètres](parametres.md) permet d'en imposer un. Toutes les couleurs et ombres existent dans les deux thèmes ; les composants ne codent aucune couleur.

## Couleurs

| Token                 | Clair                   | Nuit spatiale           | Usage                                                                                                                                                              |
| --------------------- | ----------------------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `ground`              | `#EEF0F8`               | `#0A0C1A`               | Fond de la fenêtre, sous les lueurs. Le contenu ne pose jamais directement dessus : il passe par un panneau en verre.                                              |
| `glow-violet`         | `rgba(139,112,232,.30)` | `rgba(139,112,232,.38)` | Lueur radiale du fond, coin haut gauche : ellipse 900×620 px centrée à 6 % / −6 %, transparente à 62 %.                                                            |
| `glow-teal`           | `rgba(64,196,170,.26)`  | `rgba(64,196,170,.26)`  | Lueur radiale du fond, coin bas droit : ellipse 820×620 px centrée à 104 % / 108 %, transparente à 60 %.                                                           |
| `star`                | `rgba(240,241,249,0)`   | `rgba(240,241,249,.55)` | Étoiles du fond (thème nuit seulement) : points de 1 à 1,5 px, opacité variable. Invisibles en clair.                                                              |
| `glass-panel-top`     | `rgba(255,255,255,.80)` | `rgba(255,255,255,.10)` | Haut du dégradé 160° des panneaux (barre latérale, carte de contenu). Avec `glass-panel-bottom`, `blur-panel` et `glass-border`.                                   |
| `glass-panel-bottom`  | `rgba(255,255,255,.52)` | `rgba(255,255,255,.03)` | Bas du dégradé des panneaux.                                                                                                                                       |
| `glass-card-top`      | `rgba(255,255,255,.72)` | `rgba(255,255,255,.08)` | Haut du dégradé des cartes posées dans un panneau (tickets, blocs).                                                                                                |
| `glass-card-bottom`   | `rgba(255,255,255,.42)` | `rgba(255,255,255,.02)` | Bas du dégradé des cartes.                                                                                                                                         |
| `glass-pill-top`      | `rgba(255,255,255,.85)` | `rgba(255,255,255,.12)` | Haut du dégradé des pilules (recherche, bouton secondaire).                                                                                                        |
| `glass-pill-bottom`   | `rgba(255,255,255,.55)` | `rgba(255,255,255,.04)` | Bas du dégradé des pilules.                                                                                                                                        |
| `glass-menu-top`      | `rgba(255,255,255,.52)` | `rgba(255,255,255,.10)` | Haut du dégradé des surfaces flottantes (menu du compte, toasts, infobulles riches) : plus limpide que les panneaux. Avec `blur-float`.                            |
| `glass-menu-bottom`   | `rgba(255,255,255,.28)` | `rgba(255,255,255,.03)` | Bas du dégradé des surfaces flottantes.                                                                                                                            |
| `glass-dialog-top`    | `rgba(255,255,255,.50)` | `rgba(255,255,255,.10)` | Haut du dégradé des dialogues qui se lisent (tickets terminés et archivés).                                                                                        |
| `glass-dialog-bottom` | `rgba(255,255,255,.26)` | `rgba(255,255,255,.03)` | Bas du dégradé des dialogues qui se lisent.                                                                                                                        |
| `glass-form-top`      | `rgba(255,255,255,.80)` | `rgba(38,40,72,.74)`    | Haut du dégradé des fenêtres où l'on saisit du texte (palette Ctrl K, nouveau projet, contenu d'un bloc) : plus dense, lisible devant une image. Avec `blur-form`. |
| `glass-form-bottom`   | `rgba(255,255,255,.66)` | `rgba(20,22,46,.70)`    | Bas du dégradé des fenêtres de saisie.                                                                                                                             |
| `glass-border`        | `rgba(255,255,255,.90)` | `rgba(240,241,249,.20)` | Bordure 1 px de toute surface en verre. Décorative : ne sert jamais seule à délimiter un contrôle.                                                                 |
| `glass-highlight`     | `rgba(255,255,255,.95)` | `rgba(240,241,249,.28)` | Reflet `inset 0 1px 0` en haut de toute surface en verre (déjà inclus dans les tokens d'ombre).                                                                    |
| `scrim`               | `rgba(40,34,110,.10)`   | `rgba(4,5,14,.50)`      | Voile derrière la palette Ctrl K et les dialogues. Pas de flou sur le voile : le flou est sur le dialogue.                                                         |
| `fg`                  | `#171A33`               | `#F0F1F9`               | Texte principal et titres, sur `ground` et sur tout verre.                                                                                                         |
| `fg-muted`            | `#575B76`               | `#A5AABE`               | Texte secondaire (descriptions, méta, compteurs, libellés de section), sur `ground` et sur tout verre.                                                             |
| `fg-nav`              | `#2A2D47`               | `#D9DBEA`               | Libellés et icônes de la barre latérale au repos, sur `glass-panel-*`.                                                                                             |
| `accent`              | `#5B4BC4`               | `#6E5DE0`               | Remplissage du bouton primaire, compteur plein, case cochée, interrupteur actif. Texte dessus : `on-accent`.                                                       |
| `accent-hover`        | `#4B3DB5`               | `#6453D8`               | Bouton primaire au survol.                                                                                                                                         |
| `accent-press`        | `#36298F`               | `#5B4BC4`               | Bouton primaire pressé.                                                                                                                                            |
| `on-accent`           | `#FFFFFF`               | `#FFFFFF`               | Texte et icônes sur `accent`, `accent-hover` et `accent-press`.                                                                                                    |
| `accent-text`         | `#4B3DB5`               | `#B9AEFA`               | Texte et icônes en accent (liens, bouton discret, eyebrow, badges d'accent), sur `ground`, tout verre et `accent-soft`.                                            |
| `accent-strong`       | `#36298F`               | `#DCD5FF`               | Libellé de l'élément de navigation actif, sur `accent-selected`.                                                                                                   |
| `accent-hover-bg`     | `rgba(91,75,196,.08)`   | `rgba(150,135,250,.08)` | Voile de survol des éléments de navigation et des lignes de liste.                                                                                                 |
| `accent-soft`         | `rgba(91,75,196,.10)`   | `rgba(150,135,250,.10)` | Fond des touches de raccourci, de l'état « synchronisation » et survol du bouton discret.                                                                          |
| `accent-selected`     | `rgba(91,75,196,.13)`   | `rgba(150,135,250,.13)` | Fond de l'élément de navigation actif, de la ligne choisie dans la palette et du badge « En cours ».                                                               |
| `accent-press-bg`     | `rgba(91,75,196,.16)`   | `rgba(150,135,250,.16)` | Bouton discret pressé.                                                                                                                                             |
| `accent-halo`         | `rgba(91,75,196,.20)`   | `rgba(150,135,250,.20)` | Halo 3 px autour d'un champ qui a le focus.                                                                                                                        |
| `focus-ring`          | `#5B4BC4`               | `#B9AEFA`               | Anneau de focus clavier : 2 px plein, décalé de 2 px, sur tout élément interactif. 3:1 au moins sur `ground` et tout verre.                                        |
| `line`                | `rgba(23,26,51,.14)`    | `rgba(240,241,249,.18)` | Séparateurs, contour des labels de projet et des touches de raccourci. Décoratif.                                                                                  |
| `control-border`      | `rgba(23,26,51,.50)`    | `rgba(240,241,249,.42)` | Contour des champs, des cases à cocher et de la piste d'interrupteur éteinte : 3:1 sur le verre.                                                                   |
| `field-bg`            | `rgba(255,255,255,.75)` | `rgba(255,255,255,.05)` | Fond des champs de saisie.                                                                                                                                         |
| `control-bg`          | `rgba(255,255,255,.70)` | `rgba(240,241,249,.08)` | Fond des boutons ronds (« + » de la barre latérale, contrôles de fenêtre).                                                                                         |
| `success`             | `#15614D`               | `#7FDCC6`               | Texte et icône de succès (Synchronisé, Terminé), sur tout verre et `success-soft`. Toujours avec une icône ou un mot.                                              |
| `success-soft`        | `rgba(47,165,133,.15)`  | `rgba(92,196,160,.16)`  | Fond d'un état ou badge de succès.                                                                                                                                 |
| `warning`             | `#784E00`               | `#F1C77A`               | Texte et icône d'avertissement (Hors ligne, priorité Haute), sur tout verre et `warning-soft`.                                                                     |
| `warning-soft`        | `rgba(217,154,38,.17)`  | `rgba(232,181,90,.16)`  | Fond d'un état ou badge d'avertissement.                                                                                                                           |
| `danger`              | `#963322`               | `#FFAB99`               | Texte et icône d'erreur et d'action destructrice (Se déconnecter, Supprimer, Urgente), sur tout verre et `danger-soft`.                                            |
| `danger-soft`         | `rgba(208,69,58,.12)`   | `rgba(255,123,102,.14)` | Fond d'un état ou badge d'erreur, survol du bouton danger.                                                                                                         |
| `danger-soft-strong`  | `rgba(208,69,58,.20)`   | `rgba(255,123,102,.22)` | Bouton danger pressé.                                                                                                                                              |
| `danger-mark`         | `#D0453A`               | `#FF7B66`               | Point de notification, contour d'un champ en erreur, anneau de focus du bouton danger. Jamais du texte.                                                            |
| `danger-line`         | `rgba(180,64,42,.40)`   | `rgba(255,158,138,.45)` | Contour du bouton danger et du bouton « Réessayer ».                                                                                                               |
| `info`                | `#294FA2`               | `#B5C6F4`               | Texte de la priorité Moyenne et des informations neutres, sur tout verre et `info-soft`.                                                                           |
| `info-soft`           | `rgba(90,120,200,.15)`  | `rgba(143,166,232,.16)` | Fond d'un badge d'information.                                                                                                                                     |
| `neutral`             | `#3A3E5C`               | `#D9DBEA`               | Texte des badges neutres (À faire, priorité Basse), sur `neutral-soft`.                                                                                            |
| `neutral-soft`        | `rgba(23,26,51,.07)`    | `rgba(240,241,249,.08)` | Fond des badges neutres.                                                                                                                                           |
| `tooltip-bg`          | `#171A33`               | `#F0F1F9`               | Fond plein des infobulles (pas de verre : lisibilité d'abord).                                                                                                     |
| `tooltip-fg`          | `#F0F1F9`               | `#171A33`               | Texte des infobulles, sur `tooltip-bg`.                                                                                                                            |
| `project-blue`        | `#5A78C8`               | `#5A78C8`               | Planète de projet bleue (dégradé radial #D9E6FF → #5A78C8 à 60 % → #243463) et label « api ».                                                                      |
| `project-copper`      | `#D7775A`               | `#D7775A`               | Planète de projet cuivre (#FFE1D0 → #D7775A → #6B2A1F) et label « ui ».                                                                                            |
| `project-teal`        | `#3FA886`               | `#3FA886`               | Planète de projet sarcelle (#E6FFF4 → #5CC4A0 → #1D5A48) et label « docs ».                                                                                        |
| `sun`                 | `#F4B05F`               | `#F4B05F`               | Soleil du logo (dégradé radial #FFF4DC → #F4B05F à 45 % → #C4552C).                                                                                                |

Contrastes vérifiés dans les deux thèmes, sur `ground` et sur chaque verre, y compris sous la lueur violette : texte ≥ 4.5:1, contours de contrôles, `focus-ring` et `danger-mark` ≥ 3:1, `on-accent` ≥ 4.5:1 sur `accent`, `accent-hover` et `accent-press`. Les statuts sont toujours doublés d'une icône ou d'un mot.

### Couleurs de feature

La couleur d'une feature est enregistrée avec elle dans l'API. Le choix se limite à huit teintes, les mêmes dans les deux thèmes, proposées dans cet ordre :

| Teinte   | Valeur    |
| -------- | --------- |
| Bleu     | `#5A78C8` |
| Violet   | `#8C6FE0` |
| Rose     | `#CF6AA6` |
| Cuivre   | `#D7775A` |
| Ambre    | `#F4B05F` |
| Vert     | `#7FA84F` |
| Sarcelle | `#3FA886` |
| Gris     | `#8A8FA8` |

Le point de couleur accompagne toujours le nom de la feature, il ne la désigne jamais seul. Une autre couleur venue de l'API s'affiche telle quelle.

### Couleurs de projet

La [couleur d'un projet](projets-et-tickets.md#couleur-dun-projet) se choisit parmi sept, les mêmes dans les deux thèmes, proposées dans cet ordre. La planète est un dégradé radial centré à 35 % / 35 %, avec la valeur du milieu à 60 %. Le fond de l'image est un dégradé à 150°.

| Couleur  | Planète                           | Fond clair            | Fond nuit             |
| -------- | --------------------------------- | --------------------- | --------------------- |
| Bleu     | `#D9E6FF` → `#5A78C8` → `#243463` | `#E3EAFB` → `#C9D5F4` | `#18224A` → `#0E1430` |
| Cuivre   | `#FFE1D0` → `#D7775A` → `#6B2A1F` | `#FBEAE2` → `#F3D2C4` | `#3A2130` → `#1A1026` |
| Sarcelle | `#E6FFF4` → `#5CC4A0` → `#1D5A48` | `#DFF4EC` → `#BFE5D7` | `#12363A` → `#0B1A28` |
| Rose     | `#FFE4F1` → `#D272AB` → `#64234A` | `#FBE7F1` → `#F2CCE0` | `#3A1C34` → `#1A1024` |
| Violet   | `#F1E4FF` → `#9A66DA` → `#3F2272` | `#F0E7FB` → `#DDCCF5` | `#2C1B4E` → `#150F2E` |
| Olive    | `#F8FAD6` → `#A6AC4B` → `#474A17` | `#F3F5E0` → `#E1E5BC` | `#2F321C` → `#151A18` |
| Gris     | `#F3F5FB` → `#8F95AD` → `#3A3F56` | `#EDEFF5` → `#D5D9E5` | `#262B3E` → `#111420` |

L'ambre n'y est pas : c'est la couleur du soleil. Le violet et l'olive sont décalés par rapport au violet et au vert des features, pour s'éloigner du bleu et de la sarcelle.

## Verre

| Surface                                          | Dégradé 160°                             | Flou                             | Ombre            | Rayon          |
| ------------------------------------------------ | ---------------------------------------- | -------------------------------- | ---------------- | -------------- |
| Panneau (barre latérale, carte de contenu)       | `glass-panel-top` → `glass-panel-bottom` | `blur-panel`                     | `shadow-panel`   | `radius-panel` |
| Carte (ticket, bloc)                             | `glass-card-*`                           | `blur-panel`                     | `shadow-card`    | `radius-inner` |
| Pilule (recherche, bouton secondaire)            | `glass-pill-*`                           | `blur-panel`                     | `shadow-control` | `radius-pill`  |
| Flottant (menu du compte, toast)                 | `glass-menu-*`                           | `blur-float` / `blur-float-nuit` | `shadow-float`   | `radius-panel` |
| Dialogue (terminés, archivés)                    | `glass-dialog-*`                         | `blur-float` / `blur-float-nuit` | `shadow-dialog`  | `radius-panel` |
| Fenêtre de saisie (palette Ctrl K, projet, bloc) | `glass-form-*`                           | `blur-form` / `blur-form-nuit`   | `shadow-dialog`  | `radius-panel` |

Toutes ont une bordure 1 px `glass-border`. Derrière la palette et les fenêtres, le voile `scrim` sans flou.

Une fenêtre de saisie passe devant les planètes et les images des projets. Le verre des dialogues y laisserait le texte secondaire descendre à 1.9:1 en nuit. `glass-form-*` le garde au-dessus de 5:1 dans les deux thèmes, mesuré devant une planète.

| Flou              | Valeur                     | Usage                                                                  |
| ----------------- | -------------------------- | ---------------------------------------------------------------------- |
| `blur-panel`      | `blur(18px)`               | Flou d'arrière-plan des panneaux, cartes et pilules (les deux thèmes). |
| `blur-float`      | `blur(16px) saturate(1.7)` | Flou des surfaces flottantes et des dialogues, thème clair.            |
| `blur-float-nuit` | `blur(14px) saturate(1.6)` | Flou des surfaces flottantes et des dialogues, thème nuit spatiale.    |
| `blur-form`       | `blur(28px) saturate(1.7)` | Flou des fenêtres de saisie, thème clair.                              |
| `blur-form-nuit`  | `blur(28px) saturate(1.6)` | Flou des fenêtres de saisie, thème nuit spatiale.                      |

| Ombre            | Clair                                                                  | Nuit spatiale                                                      | Usage                                                                             |
| ---------------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| `shadow-panel`   | `inset 0 1px 0 rgba(255,255,255,.95), 0 12px 32px rgba(40,40,110,.09)` | `inset 0 1px 0 rgba(240,241,249,.28), 0 12px 32px rgba(0,0,0,.32)` | Barre latérale et carte de contenu.                                               |
| `shadow-card`    | `inset 0 1px 0 rgba(255,255,255,.95), 0 12px 32px rgba(40,40,110,.07)` | `inset 0 1px 0 rgba(240,241,249,.28), 0 12px 32px rgba(0,0,0,.25)` | Cartes posées dans un panneau.                                                    |
| `shadow-control` | `inset 0 1px 0 rgba(255,255,255,.95), 0 6px 18px rgba(40,40,110,.08)`  | `inset 0 1px 0 rgba(240,241,249,.28), 0 6px 18px rgba(0,0,0,.28)`  | Pilule de recherche, bouton secondaire.                                           |
| `shadow-float`   | `inset 0 1px 0 rgba(255,255,255,.95), 0 18px 44px rgba(40,40,110,.16)` | `inset 0 1px 0 rgba(240,241,249,.28), 0 18px 44px rgba(0,0,0,.56)` | Menu du compte, toasts.                                                           |
| `shadow-dialog`  | `inset 0 1px 0 rgba(255,255,255,.95), 0 28px 64px rgba(40,40,110,.20)` | `inset 0 1px 0 rgba(240,241,249,.28), 0 28px 64px rgba(0,0,0,.60)` | Palette Ctrl K et dialogues.                                                      |
| `shadow-accent`  | `0 6px 16px rgba(91,75,196,.30)`                                       | `0 6px 16px rgba(150,135,250,.30)`                                 | Bouton primaire au repos et au survol (retirée quand il est pressé ou désactivé). |
| `shadow-thumb`   | `0 1px 3px rgba(0,0,0,.25)`                                            | `0 1px 3px rgba(0,0,0,.25)`                                        | Pastille d'interrupteur.                                                          |

## Typographie

Montserrat (`display`) pour le nom de l'app, les titres et les libellés de section ; Inter (`body`) pour toute l'interface. Polices Google Fonts (licence OFL), à embarquer dans l'app.

| Style           | Famille | Taille / interligne | Graisse | Usage                                                                 |
| --------------- | ------- | ------------------- | ------- | --------------------------------------------------------------------- |
| `page-title`    | display | 26px / 32px         | 700     | Titre de la page, en haut de la carte de contenu.                     |
| `section-title` | display | 16px / 22px         | 700     | Titre d'un bloc dans une page.                                        |
| `brand`         | display | 15px / 20px         | 700     | Nom de l'app à côté du logo.                                          |
| `eyebrow`       | display | 11px / 16px         | 700     | Surtitre en capitales, en `accent-text`, au-dessus du titre de page.  |
| `nav-section`   | display | 11px / 16px         | 700     | Libellé de section de la barre latérale, en capitales, en `fg-muted`. |
| `palette-input` | body    | 16px / 22px         | 400     | Saisie de la palette Ctrl K.                                          |
| `body`          | body    | 14px / 20px         | 400     | Texte courant, champs, lignes de liste.                               |
| `body-strong`   | body    | 14px / 20px         | 600     | Libellé de bouton, titre de toast, élément actif.                     |
| `nav-label`     | body    | 14px / 20px         | 500     | Élément de navigation au repos (600 quand il est actif).              |
| `label`         | body    | 12px / 16px         | 600     | Libellé de champ, en-tête de groupe.                                  |
| `caption`       | body    | 12px / 16px         | 400     | Méta, aide sous un champ, description de toast.                       |
| `badge`         | body    | 11px / 14px         | 600     | Badges, compteurs, touches de raccourci.                              |

## Espacement, gabarits, rayons, durées

| Token             | Valeur  | Usage                                                                                               |
| ----------------- | ------- | --------------------------------------------------------------------------------------------------- |
| `space-2`         | `2px`   | Écart entre les éléments de navigation (densité confortable).                                       |
| `space-4`         | `4px`   | Écart entre les touches d'un raccourci, marges internes minimes.                                    |
| `space-6`         | `6px`   | Écart icône/texte dans un badge ou un bouton ; libellé/champ.                                       |
| `space-8`         | `8px`   | Écart entre badges ; padding horizontal des badges (10 px pour les étiquettes).                     |
| `space-10`        | `10px`  | Marge de la fenêtre autour des panneaux ; écart entre panneaux.                                     |
| `space-12`        | `12px`  | Padding horizontal des éléments de navigation et des champs ; écart icône/libellé en navigation.    |
| `space-16`        | `16px`  | Écart entre sections de la barre latérale ; padding horizontal des boutons.                         |
| `space-20`        | `20px`  | Écart entre groupes dans un panneau.                                                                |
| `space-24`        | `24px`  | Padding des panneaux secondaires et des cartes.                                                     |
| `space-28`        | `28px`  | Padding vertical de la carte de contenu (28 px × 30 px).                                            |
| `sidebar-width`   | `256px` | Largeur de la barre latérale (min 220 px).                                                          |
| `header-height`   | `58px`  | Hauteur de l'en-tête de la fenêtre et du haut de la barre latérale.                                 |
| `nav-item-height` | `36px`  | Hauteur d'un élément de navigation.                                                                 |
| `control-height`  | `36px`  | Hauteur des boutons et de la pilule de recherche.                                                   |
| `field-height`    | `38px`  | Hauteur des champs de saisie et des lignes de la palette.                                           |
| `icon-nav`        | `18px`  | Icônes de navigation.                                                                               |
| `icon-ui`         | `16px`  | Icônes dans les boutons, champs et l'en-tête.                                                       |
| `icon-status`     | `20px`  | Icônes des toasts et des états de synchronisation.                                                  |
| `radius-check`    | `6px`   | Case à cocher, touche de raccourci.                                                                 |
| `radius-label`    | `8px`   | Labels de projet, infobulles.                                                                       |
| `radius-item`     | `10px`  | Éléments de navigation, champs, lignes de la palette et des menus.                                  |
| `radius-inner`    | `14px`  | Blocs internes d'un panneau, états de synchronisation.                                              |
| `radius-panel`    | `18px`  | Panneaux, carte de contenu, menu du compte, palette, toasts.                                        |
| `radius-pill`     | `999px` | Boutons, recherche, badges, compteurs, interrupteurs.                                               |
| `duration-hover`  | `120ms` | Survol et pression (couleur de fond, échelle). Proposition, à valider à l'usage.                    |
| `duration-float`  | `160ms` | Apparition d'un menu, d'un toast ou de la palette (fondu + 4 px). Proposition, à valider à l'usage. |
| `duration-theme`  | `500ms` | Fondu de l'ancien thème vers le nouveau, sur toute la fenêtre.                                      |

## États

- Survol : voile `accent-hover-bg` (navigation, lignes) ou teinte `accent-hover` (bouton primaire).
- Focus clavier : anneau `focus-ring` 2 px plein, décalé de 2 px (à l'intérieur dans la barre latérale). Champs : contour `focus-ring` + halo 3 px `accent-halo`.
- Actif : fond `accent-selected`, texte `accent-strong`, graisse 600.
- Pressé : `accent-press` (ou voile plus marqué) et échelle 97 %.
- Désactivé : 45 % d'opacité, sans ombre. Fonction à venir : atténuée avec un badge « Bientôt ».
- Mouvement : survols en `duration-hover`, apparitions en `duration-float` (fondu + 4 px), changement de thème en fondu de `duration-theme`. Seules animations continues : l'icône de synchronisation et les contours d'une page qui se charge. Rien ne bouge sous « réduire les animations ».

## Composants

| Composant      | Rôle                                                                                                                                                        |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| GlassPanel     | Les quatre surfaces en verre.                                                                                                                               |
| Button         | Primaire (un par vue), secondaire en verre, discret, danger, rond ; 5 états.                                                                                |
| NavItem        | Entrée de la barre latérale : repos, survol, actif, focus, nouveauté, « Bientôt ».                                                                          |
| CommandPalette | Palette Ctrl K : résultats groupés et aperçu ([recherche.md](recherche.md)).                                                                                |
| AccountMenu    | Bloc compte et son menu flottant (Profil, Sessions et appareils, Thème, Raccourcis, Se déconnecter).                                                        |
| Tabs           | Onglets soulignés : texte `fg-muted`, actif en `fg` graisse 600 avec un trait `accent` de 2 px. Sert aussi aux petits choix (FR / EN, Terminés / Archivés). |
| TextField      | Champ (repos, focus, erreur, désactivé) et pilule de recherche.                                                                                             |
| Checkbox       | Sous-tickets : cochée = barrée et atténuée.                                                                                                                 |
| Switch         | Réglage appliqué immédiatement.                                                                                                                             |
| Badge          | Statuts du Kanban (forme + couleur), priorités, labels de projet, compteurs.                                                                                |
| SyncStatus     | Synchronisé, synchronisation, hors ligne, échec + « Réessayer ».                                                                                            |
| Toast          | Succès avec « Annuler », information, erreur persistante avec « Réessayer ».                                                                                |
| Contours       | Formes grises d'une page qui se charge ([chargement-et-erreurs.md](chargement-et-erreurs.md)).                                                              |
| Tooltip        | Infobulle pleine et touches de raccourci.                                                                                                                   |

Le détail de chaque composant (anatomie, états, règles d'usage) est dans l'artefact design system.

## Ton

Français, casse de phrase, pas de point d'exclamation ni d'emoji. Jamais de « tu » ni de « vous » : les textes se passent de pronom (« Projets, tickets et diagrammes, réunis au même endroit »). Boutons à l'infinitif ou en nom court (« Exporter », « Réessayer »). Les erreurs disent quoi faire (« Le projet ne peut pas être publié sans meta title. »).

## Icônes et décor

- Icônes [Phosphor](https://phosphoricons.com) (MIT, `@phosphor-icons/core`), graisse **regular** uniquement, en SVG inline `currentColor` : 18 px en navigation, 16 px dans les contrôles, 20 px dans les toasts et états.
- Logo : soleil en dégradé (#FFF4DC → #F4B05F → #C4552C) cerclé d'une orbite en accent, suivi de « Overkill ».
- Projets : une planète en dégradé radial par projet, gardée partout (navigation, palette, labels).
- Les grandes planètes sont réservées au contenu de la page [Accueil](accueil.md) et à l'éclipse d'une [page qui n'a pas pu être lue](chargement-et-erreurs.md) ; pas d'illustration dans le chrome.

## Contrainte technique

Le rendu repose sur un vrai flou d'arrière-plan (`backdrop-filter`). Le toolkit retenu, GTK 4.22, le rend nativement dans sa CSS ([décision 0002](decisions/0002-gtk4-libadwaita-rust.md)). Sans flou, chaque verre devient son dégradé posé sur un fond uni plus opaque, plutôt que de supprimer les surfaces.
