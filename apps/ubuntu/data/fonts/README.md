# Polices

Les deux polices du design system, en version variable (une seule graisse par fichier ne suffirait pas : l'interface utilise 400 à 700).

| Fichier                   | Police     | Source                                                                                                             | Licence                                               |
| ------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------- |
| `Inter-Variable.ttf`      | Inter      | [google/fonts, `ofl/inter`](https://github.com/google/fonts/tree/main/ofl/inter), `Inter[opsz,wght].ttf`           | SIL OFL 1.1, [OFL-Inter.txt](OFL-Inter.txt)           |
| `Montserrat-Variable.ttf` | Montserrat | [google/fonts, `ofl/montserrat`](https://github.com/google/fonts/tree/main/ofl/montserrat), `Montserrat[wght].ttf` | SIL OFL 1.1, [OFL-Montserrat.txt](OFL-Montserrat.txt) |

Téléchargées le 22/12/2026 et renommées. Elles sont embarquées dans le binaire, puis déclarées à Pango au démarrage ([src/fonts.rs](../../src/fonts.rs)).
