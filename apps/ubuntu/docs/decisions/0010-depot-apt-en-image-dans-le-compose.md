# 0010 — Dépôt apt publié en image, servi par le compose

- Statut : Accepté
- Remplace la publication de la [décision 0009](0009-distribution-par-depot-apt.md). Le reste de 0009 tient : paquet `.deb`, dépôt apt signé, construit par GitHub Actions.

## Contexte

La décision 0009 poussait le dépôt apt sur une branche `apt`, qu'une seconde application Dokploy devait servir en statique. À l'usage :

- la branche `apt` est une seconde ligne dans le dépôt GitHub, sans rapport avec le code, réécrite à chaque publication ;
- il faut une seconde application dans Dokploy, à configurer et à surveiller à part du compose.

GitHub n'a pas de registre pour les paquets Debian : ses registres couvrent npm, Maven, NuGet, RubyGems et les images Docker.

Options comparées en janvier 2027, sans les essayer toutes :

| Option                                       | Pour                                                        | Contre                                                                                  |
| -------------------------------------------- | ----------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Image Docker sur le registre de GitHub       | Rien d'autre que `main`. Un service de plus dans le compose | La CI doit demander un déploiement à Dokploy. Le compose dépend du registre de GitHub   |
| Branche `apt` et application statique (0009) | Aucune clé de Dokploy dans GitHub                           | Une branche et une application à part                                                   |
| GitHub Pages                                 | Rien sur le serveur                                         | Le dépôt apt quitte le serveur et le compose. Un domaine de plus à déclarer chez GitHub |
| Service du compose qui compile l'app         | Ni registre ni CI                                           | La compilation Rust et la clé de signature sur le serveur de l'API, à chaque push       |

## Décision

- GitHub Actions construit le dépôt apt comme avant, puis le publie en **image Docker** sur le registre de GitHub : `ghcr.io/pierre-gaillard-dev/dashboard-apt:latest`. L'image est un nginx qui sert les fichiers déjà signés (`packaging/Dockerfile`).
- `compose.yml` a un service **`apt`** qui fait tourner cette image, à côté de l'API. Son domaine, `apt.pierre-gaillard.dev`, se déclare dans Dokploy comme celui de l'API.
- À la fin du workflow, la CI **demande un déploiement** à Dokploy par son API : Dokploy a déjà déployé le push, avant que l'image ne soit prête.
- La branche `apt` n'est plus utilisée.

## Conséquences

- Tout part de `main` : une seule branche, un seul compose, une seule application dans Dokploy.
- L'image est publique, comme le dépôt GitHub dont elle prend la visibilité. Elle ne contient que ce que le dépôt apt publie déjà.
- GitHub détient une clé de l'API de Dokploy. Sans elle, l'image est publiée mais le déploiement reste à lancer à la main.
- Un déploiement du compose tire l'image `apt` : si le registre de GitHub ne répond pas, le déploiement échoue, API comprise. Les conteneurs en place continuent de tourner.
- Un push qui touche l'app Ubuntu déploie deux fois : au push, puis à la fin du workflow.
- Le serveur ne compile toujours rien et ne détient toujours aucune clé de signature.
