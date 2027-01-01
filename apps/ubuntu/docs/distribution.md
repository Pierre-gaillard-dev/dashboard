# Distribution

> Le workflow construit et signe le dépôt sur GitHub. Le servir depuis le compose reste à mettre en place : [étapes 3 à 5](#mise-en-place).

L'app s'installe et se met à jour avec `apt`, depuis un dépôt servi sur `https://apt.pierre-gaillard.dev` (décisions [0009](decisions/0009-distribution-par-depot-apt.md) et [0010](decisions/0010-depot-apt-en-image-dans-le-compose.md)).

## Parcours d'une version

1. Un push sur `main` qui touche `apps/ubuntu/` (hors documentation) lance le workflow `.github/workflows/ubuntu-package.yml`. Il se lance aussi à la main, depuis l'onglet Actions de GitHub.
2. Le workflow compile l'app dans un conteneur `ubuntu:26.04`, construit le paquet, puis le dépôt apt signé.
3. Il met le dépôt dans une image Docker, un nginx qui sert ces fichiers (`packaging/Dockerfile`), et la publie sur le registre de GitHub : `ghcr.io/pierre-gaillard-dev/dashboard-apt:latest`.
4. Il demande un déploiement à Dokploy. Le service `apt` de `compose.yml` tire la nouvelle image et la sert.
5. Le poste voit la nouvelle version au prochain `apt update`.

Dokploy déploie aussi le compose dès le push, avant la fin du workflow : ce premier déploiement garde l'ancienne image, d'où la demande de l'étape 4.

## Le paquet

`packaging/build-deb.sh` le construit à partir du binaire release, avec les seuls outils de `dpkg-dev`.

| Élément     | Détail                                                                                                                                                             |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Contenu     | `/usr/bin/overkill`, son lanceur (`packaging/dev.overkill.Dashboard.desktop`) et son icône. Polices, styles, icônes et schéma des préférences sont dans le binaire |
| Version     | Celle de `Cargo.toml`, puis le moment du dernier commit en UTC : `0.1.0+202701011205`. Chaque commit de `main` donne une version plus haute, qu'apt installe       |
| Dépendances | Lues dans le binaire par `dpkg-shlibdeps` (GTK, libadwaita, GLib…). `gnome-keyring` est recommandé, pour le trousseau                                              |
| Cible       | `amd64`, et la version d'Ubuntu qui a construit le paquet : Ubuntu 26.04                                                                                           |
| Réglages    | L'adresse de l'API et le client Google sont lus à la compilation (`.env.example`). En CI, ils viennent de GitHub                                                   |

## Le dépôt

`packaging/build-repo.sh` range les paquets dans un dossier prêt à être servi :

```
├── dists/stable/
│   ├── InRelease                       # L'index, signé : ce qu'apt vérifie
│   ├── Release, Release.gpg            # Le même, signature à part
│   └── main/binary-amd64/Packages(.gz) # Les paquets, avec leur empreinte
├── pool/main/o/overkill/               # Le paquet
├── overkill.gpg                        # La clé publique du dépôt
└── overkill.sources                    # La déclaration du dépôt, à poser sur le poste
```

- La signature porte sur l'index, qui contient l'empreinte du paquet. Un index ou un paquet modifié est refusé par apt, comme un dépôt signé par une autre clé.
- La clé privée n'est que dans les secrets de GitHub. L'image, et donc le serveur, ne contient que des fichiers déjà signés.
- Le dépôt ne contient que le dernier paquet : apt ne permet pas de revenir à une version précédente.

## Mise en place

À faire une fois, dans cet ordre.

### 1. Clé de signature

```bash
gpg --quick-generate-key "Depot apt Overkill" ed25519 sign never
```

```bash
gpg --armor --export-secret-keys "Depot apt Overkill"
```

La seconde commande affiche la clé privée, à copier dans le secret `APT_GPG_PRIVATE_KEY`. En garder une copie en lieu sûr : une clé perdue oblige à en installer une nouvelle sur chaque poste.

### 2. Réglages dans GitHub

Dans les réglages du dépôt, « Secrets and variables », « Actions ».

| Nom                             | Type     | Valeur                                                                 |
| ------------------------------- | -------- | ---------------------------------------------------------------------- |
| `APT_GPG_PRIVATE_KEY`           | Secret   | La clé privée exportée                                                 |
| `APT_GPG_PASSPHRASE`            | Secret   | Sa phrase secrète, si elle en a une                                    |
| `OVERKILL_GOOGLE_CLIENT_ID`     | Secret   | Le client OAuth « Application de bureau », comme dans `.env`           |
| `OVERKILL_GOOGLE_CLIENT_SECRET` | Secret   | Son secret, comme dans `.env`                                          |
| `OVERKILL_API_URL`              | Variable | L'adresse de l'API de production                                       |
| `APT_URL`                       | Variable | L'adresse du dépôt, si ce n'est pas `https://apt.pierre-gaillard.dev`  |
| `DOKPLOY_URL`                   | Variable | L'adresse de Dokploy, sans chemin                                      |
| `DOKPLOY_COMPOSE_ID`            | Variable | L'identifiant du compose dans Dokploy : la fin de l'adresse de sa page |
| `DOKPLOY_API_KEY`               | Secret   | Une clé de l'API de Dokploy, créée dans son profil (« API keys »)      |

Le workflow s'arrête avec un message s'il manque la clé, l'adresse de l'API ou le client Google. S'il manque un réglage de Dokploy, il publie l'image et prévient que le déploiement reste à lancer.

### 3. Première image

Le service `apt` du compose a besoin de son image : tant qu'elle n'existe pas, un déploiement du compose échoue.

- Lancer le workflow « Paquet Ubuntu », par un push ou à la main depuis l'onglet Actions.
- Dans GitHub, l'image apparaît dans les « Packages » du dépôt. Elle doit être publique, comme le dépôt, pour que le serveur la tire sans identifiants.

### 4. Dokploy

- Un enregistrement DNS `apt.pierre-gaillard.dev` vers le serveur.
- Sur le compose, un second domaine : service `apt`, hôte `apt.pierre-gaillard.dev`, port 80, en HTTPS.
- Un déploiement, pour que le domaine soit pris en compte.

### 5. Sur le poste

```bash
sudo curl -fsSLo /etc/apt/keyrings/overkill.gpg https://apt.pierre-gaillard.dev/overkill.gpg
```

```bash
sudo curl -fsSLo /etc/apt/sources.list.d/overkill.sources https://apt.pierre-gaillard.dev/overkill.sources
```

```bash
sudo apt update && sudo apt install overkill
```

`gpg --show-keys /etc/apt/keyrings/overkill.gpg` affiche l'empreinte de la clé reçue, à comparer avec celle de la clé créée à l'étape 1.

## Mises à jour

`sudo apt update && sudo apt upgrade`, ou le gestionnaire de mises à jour d'Ubuntu.

Les mises à jour sans intervention d'Ubuntu ne couvrent que ses propres dépôts. Pour y ajouter celui-ci, un fichier `/etc/apt/apt.conf.d/52overkill` :

```
Unattended-Upgrade::Origins-Pattern {
        "origin=Overkill";
};
```

## Essayer en local

```bash
cargo build --release --locked
```

```bash
packaging/build-deb.sh
```

Le paquet est écrit dans `target/deb/`. `dpkg-deb -I` montre ses dépendances, `dpkg-deb -c` son contenu.

`packaging/build-repo.sh target/deb /tmp/depot` construit le dépôt avec la clé du trousseau GnuPG courant (`GNUPGHOME` pour en changer, `APT_GPG_KEY_ID` pour en choisir une).

## Ce qui n'est pas vérifié

- Le workflow a tourné sur GitHub dans sa première forme, qui publiait sur une branche. Le job qui publie l'image et demande le déploiement n'a pas encore tourné, et l'image n'a pas été construite en local.
- La visibilité de l'image à sa première publication, et la demande de déploiement à Dokploy.
- L'installation du paquet et le lancement de l'app installée.
- Le fichier des mises à jour sans intervention.

## À définir

- **Icône du lanceur** : c'est la marque de l'app (`data/icons/overkill-mark.svg`), faute d'une icône dessinée pour le lanceur.
- **Fiche AppStream** : sans elle, l'app n'apparaît pas dans la logithèque d'Ubuntu.
- **Tests en CI** : le workflow ne lance pas les tests, qui demandent un affichage.
- **Deux déploiements par push** : un push qui touche l'app Ubuntu déploie le compose au push, puis à la fin du workflow. Les « Watch Paths » de Dokploy peuvent écarter `apps/ubuntu/` du premier.
- **Branche `apt`** : elle vient de la première forme du workflow et ne sert plus. À supprimer sur GitHub.
