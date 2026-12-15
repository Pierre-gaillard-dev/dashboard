# Éditeur de diagrammes

## Objectif

Un outil **100 % web et self-hosted** pour visualiser et éditer des schémas de base de données et des diagrammes libres, accessible depuis n'importe quel navigateur.

## Comportement

- Types de diagrammes :
  - **DBML** : schémas de base de données ;
  - **freeform** : MCD, MPD, cas d'utilisation…
- Sources :
  - **GitHub** : le fichier est lu directement dans le dépôt. Si une PR de modification est ouverte, on lit sa branche ; sinon la branche de référence.
  - **Base** : le contenu est stocké dans `raw_content`.
- **Modifier un diagramme GitHub** : un bouton crée une **PR** avec le diagramme modifié. Si une PR est déjà ouverte, la modification y est ajoutée en nouveau commit.
- **Structure et positionnement séparés** (comme HTML et CSS) : la structure est dans le fichier ou dans `raw_content`, les positions (X, Y) dans `layout_metadata`.
- **Sauvegarde explicite** (bouton « Save ») : rien n'est enregistré tant qu'on ne clique pas. Seule la dernière version est gardée.
- Un diagramme peut être rattaché à un projet, **sans obligation**.

## Apps concernées

- [`apps/diagram`](../../apps/diagram/README.md) : l'éditeur.
- `apps/api` : stockage, import GitHub.

## Données

[database/diagrams.md](../database/diagrams.md)

## À définir

- Le framework de `apps/diagram`.
- Le moteur de rendu et d'édition.
- L'accès à GitHub : **GitHub App** pressentie, à confirmer.
- Le format JSON du `freeform` et de `layout_metadata`.
