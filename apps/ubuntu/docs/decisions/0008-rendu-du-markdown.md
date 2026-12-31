# 0008 — Markdown lu par pulldown-cmark, affiché en widgets GTK

- Statut : Accepté

## Contexte

Le contenu d'un bloc de portfolio s'écrit en Markdown, et sa fenêtre en montre le résultat pendant la saisie ([projets-et-tickets.md](../projets-et-tickets.md#contenu-dun-bloc)). La description d'un ticket est aussi du Markdown, encore affichée en texte brut.

L'app est entièrement native ([décision 0002](0002-gtk4-libadwaita-rust.md)) : pas de vue web pour afficher du HTML. GTK ne lit pas le Markdown.

Deux façons de le lire ont été comparées en décembre 2026 :

| Option                  | Résultat                                                                                               |
| ----------------------- | ------------------------------------------------------------------------------------------------------ |
| pulldown-cmark          | La bibliothèque de `rustdoc`. Fidèle à CommonMark, en Rust pur, deux dépendances (`unicase`, `memchr`) |
| Lecteur écrit à la main | Aucune dépendance, mais limité à ce que posent les boutons, et différent du site sur les cas limites   |

## Décision

- Le Markdown est lu par **pulldown-cmark**, sans ses fonctions par défaut (pas de sortie HTML). Le texte barré et les listes de tâches sont activés.
- `ui::markdown::blocks` découpe le texte en blocs (paragraphe, titre, élément de liste, code, citation, trait), chacun avec son texte en balisage Pango. C'est une fonction pure, testée sans interface.
- Le widget `ui::Markdown` affiche un libellé GTK par bloc. Son style est dans `ui/markdown.css`.

## Conséquences

- L'aperçu suit CommonMark, comme le fera le site qui affichera ces blocs, quel que soit son outil.
- Rien n'est chargé depuis le réseau : un lien ne s'ouvre pas, une image est remplacée par son texte de remplacement en italique.
- Un tableau n'est pas mis en forme : ses lignes s'affichent comme du texte. Le HTML écrit dans le Markdown s'affiche tel quel.
- Les titres de niveau 3 à 6 ont le même style.
- L'aperçu est reconstruit à chaque saisie. Si un texte très long le rend lent, il faudra ne reconstruire que ce qui change.
- La description d'un ticket reprend le même widget pour sa lecture. Sa saisie met le texte en forme dans le champ : `ui::markdown_edit` pose une étiquette sur chaque morceau, aux positions que pulldown-cmark lui donne.
