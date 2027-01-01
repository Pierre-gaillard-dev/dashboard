# Distribution

> Le paquet et son dépôt se construisent, en local comme en CI. Rien n'est encore publié : la [mise en place](#mise-en-place) reste à faire une fois.

L'app s'installe et se met à jour avec `apt`, depuis un dépôt servi sur `https://apt.pierre-gaillard.dev` ([décision 0009](decisions/0009-distribution-par-depot-apt.md)).

## Parcours d'une version

1. Un push sur `main` qui touche `apps/ubuntu/` (hors documentation) lance le workflow `.github/workflows/ubuntu-package.yml`. Il se lance aussi à la main, depuis l'onglet Actions de GitHub.
2. Le workflow compile l'app dans un conteneur `ubuntu:26.04`, construit le paquet, puis le dépôt apt signé.
3. Il pousse le dépôt sur la branche `apt`, en un seul commit qui remplace le précédent.
4. Dokploy sert cette branche telle quelle, en fichiers statiques.
5. Le poste voit la nouvelle version au prochain `apt update`.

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
- La clé privée n'est que dans les secrets de GitHub. Le serveur ne sert que des fichiers déjà signés.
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

| Nom                             | Type     | Valeur                                                                |
| ------------------------------- | -------- | --------------------------------------------------------------------- |
| `APT_GPG_PRIVATE_KEY`           | Secret   | La clé privée exportée                                                |
| `APT_GPG_PASSPHRASE`            | Secret   | Sa phrase secrète, si elle en a une                                   |
| `OVERKILL_GOOGLE_CLIENT_ID`     | Secret   | Le client OAuth « Application de bureau », comme dans `.env`          |
| `OVERKILL_GOOGLE_CLIENT_SECRET` | Secret   | Son secret, comme dans `.env`                                         |
| `OVERKILL_API_URL`              | Variable | L'adresse de l'API de production                                      |
| `APT_URL`                       | Variable | L'adresse du dépôt, si ce n'est pas `https://apt.pierre-gaillard.dev` |

Le workflow s'arrête avec un message s'il manque la clé, l'adresse de l'API ou le client Google.

### 3. Première publication

Lancer le workflow « Paquet Ubuntu » à la main, depuis l'onglet Actions : il crée la branche `apt`.

### 4. Application Dokploy

- Un enregistrement DNS `apt.pierre-gaillard.dev` vers le serveur.
- Une nouvelle application, à côté du compose de l'API : fournisseur GitHub, ce dépôt, branche `apt`, type de build « Static ».
- Son domaine : `apt.pierre-gaillard.dev`, en HTTPS, port 80.

Dokploy redéploie l'application à chaque push sur sa branche.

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

- Le workflow n'a jamais tourné sur GitHub. Le paquet et le dépôt ont été construits en local, et le dépôt lu par `apt` avec une clé d'essai.
- L'installation du paquet et le lancement de l'app installée.
- Le redéploiement de Dokploy après un push fait par le workflow. S'il ne part pas, le bouton « Deploy » de l'application le lance.
- Le fichier des mises à jour sans intervention.

## À définir

- **Icône du lanceur** : c'est la marque de l'app (`data/icons/overkill-mark.svg`), faute d'une icône dessinée pour le lanceur.
- **Fiche AppStream** : sans elle, l'app n'apparaît pas dans la logithèque d'Ubuntu.
- **Tests en CI** : le workflow ne lance pas les tests, qui demandent un affichage.
- **Déploiement de l'API** : un push qui ne touche que l'app Ubuntu redéploie aussi l'API. Les « Watch Paths » de Dokploy peuvent l'éviter.
