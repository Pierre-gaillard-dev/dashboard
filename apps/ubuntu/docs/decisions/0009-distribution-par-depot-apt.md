# 0009 — Distribution par un dépôt apt, construit en CI

- Statut : Accepté. La publication (branche `apt`, application statique) est remplacée par la [décision 0010](0010-depot-apt-en-image-dans-le-compose.md)

## Contexte

L'app ne tourne que depuis `cargo run`. Il faut l'installer comme une application du système, et recevoir ses mises à jour sans y penser.

Le projet a déjà un serveur : Dokploy y déploie l'API à chaque push sur `main` ([déploiement](../../../../docs/deployment/README.md)). Le dépôt GitHub n'a pas encore de CI.

Le client Google et l'adresse de l'API sont compilés dans le binaire. Ils seront aussi visibles dans la version web : le paquet peut être public.

Options comparées en janvier 2027, sans les essayer toutes :

| Question                     | Option retenue                         | Options écartées                                                                                                          |
| ---------------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Format                       | Paquet `.deb` dans un dépôt apt        | Flatpak : un dépôt de plus à tenir, pour un seul poste sous Ubuntu. Téléchargement à la main : pas de mise à jour         |
| Où construire                | GitHub Actions, dans `ubuntu:26.04`    | Dokploy : la compilation Rust occuperait le serveur de l'API à chaque push, et la clé de signature devrait y être         |
| Comment publier              | Branche `apt`, servie en statique      | `rsync` par SSH : la CI aurait un accès au serveur. Image dans un registre : un registre et un webhook de plus            |
| Où servir                    | `apt.pierre-gaillard.dev`              | Un chemin de `dashboard.pierre-gaillard.dev` : une règle de proxy à maintenir à côté de l'API et de la future version web |
| Outils du paquet et du dépôt | `dpkg-dev` et `gpg`, dans deux scripts | `cargo-deb`, `reprepro`, `aptly` : des outils de plus à installer, pour un seul paquet                                    |

## Décision

- L'app est distribuée en **paquet `.deb`**, dans un **dépôt apt signé** servi sur `https://apt.pierre-gaillard.dev`.
- **GitHub Actions** construit le paquet et le dépôt à chaque push sur `main` qui touche `apps/ubuntu/`, dans un conteneur de la version d'Ubuntu visée.
- Le dépôt est poussé sur la **branche `apt`**, en un seul commit remplacé à chaque fois. Une application Dokploy statique sert cette branche.
- La **clé de signature** n'existe que dans les secrets de GitHub.
- La **version** du paquet est celle de `Cargo.toml` suivie du moment du dernier commit : chaque commit publié est une mise à jour.
- Le paquet et le dépôt sont construits par `packaging/build-deb.sh` et `packaging/build-repo.sh`, qui tournent aussi en local.

Le détail et la mise en place sont dans [distribution.md](../distribution.md).

## Conséquences

- Publier, c'est pousser sur `main`. Il n'y a pas d'étape de version à la main, ni de version « stable » distincte de `main`.
- Le paquet ne vaut que pour Ubuntu 26.04 en `amd64`. Une autre version d'Ubuntu demande un second conteneur de build et une seconde suite dans le dépôt.
- Le dépôt ne garde que le dernier paquet : revenir en arrière, c'est republier un commit plus ancien.
- La branche `apt` contient un binaire. Elle reste petite parce que son unique commit est remplacé.
- Le serveur ne détient aucun secret de la distribution. Perdre la clé de signature oblige à en installer une nouvelle sur chaque poste.
- La CI ne lance pas les tests : ils demandent un affichage. Un paquet peut donc partir d'un commit dont les tests échouent.
