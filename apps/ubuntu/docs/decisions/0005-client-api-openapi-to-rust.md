# 0005 — Client de l'API généré par openapi-to-rust

- Statut : Accepté

## Contexte

L'app ne connaît l'API qu'à travers `packages/shared/openapi.yaml` ([contrat d'API](../../../../docs/architecture/api-contract.md)) et doit générer son client depuis ce fichier. Le contrat est en OpenAPI 3.1 : ses champs nullables s'écrivent `type: [string, "null"]`.

Cinq générateurs Rust ont été comparés en décembre 2026 :

| Outil             | Résultat                                                                                |
| ----------------- | --------------------------------------------------------------------------------------- |
| progenitor        | Le plus utilisé, mais refuse l'OpenAPI 3.1                                              |
| openapi-generator | Demande Java ; 3.1 en bêta, `anyOf`, `allOf`, `null` et `uuid` non gérés côté Rust      |
| ploidy            | Presque pas utilisé                                                                     |
| oas3-gen          | Génère et compile, mais ne distingue pas « champ absent » et « champ vidé »             |
| openapi-to-rust   | Génère et compile du premier coup ; distingue les trois états d'un champ de mise à jour |

oas3-gen et openapi-to-rust ont été essayés sur le vrai contrat. Le contrat a 19 champs de mise à jour à la fois optionnels et nullables (`body`, `priority`, `parentId`, `coverUrl`…) : ne pas y toucher et les vider sont deux requêtes différentes. openapi-to-rust les rend en `Option<Option<T>>` et envoie `{"body":null}` pour vider. oas3-gen ne peut pas l'exprimer.

## Décision

- Le client est généré par **openapi-to-rust**, version **0.26.0**, lancé en ligne de commande.
- Sa configuration est dans `openapi-to-rust.toml`, à la racine de l'app.
- Le code généré est **commité** dans `src/api/` et n'est jamais modifié à la main.
- Chaque route du contrat porte un **`operationId`**, qui donne son nom à la méthode du client (`listProjects` → `list_projects`).

## Conséquences

- Après une modification du contrat : `openapi-to-rust generate`. `openapi-to-rust generate --check` échoue si `src/api/` n'est plus à jour.
- L'outil est jeune et maintenu par une seule personne. Le risque est limité : le code généré est dans le dépôt, l'app compile sans l'outil, et sa version est figée (elle est inscrite dans l'en-tête des fichiers générés).
- Chaque opération a son type d'erreur, avec une variante par réponse d'erreur déclarée (`Status404`, `Status409`…).
- Le client repose sur `reqwest`, donc sur tokio, alors que GTK a sa propre boucle : le pont entre les deux reste à définir ([stack.md](../stack.md#à-définir)).
- Le jeton est fixé à la construction du client. Son renouvellement est l'affaire de `services/`.
- Typage incomplet par endroits : les identifiants de chemin sont du texte libre, et un tableau d'`uuid` (`labelIds`) sort en `Vec<String>`.
- Les longueurs et motifs du contrat ne sont pas vérifiés avant l'envoi : l'API reste seule juge.
- `src/api/` est exclu du formatage (`rustfmt::skip`) et de clippy, pour que le code reste identique à ce que l'outil produit.
- Le client contient toutes les routes, y compris celles que l'app n'appelle pas (portfolio, connexion web).
- Le client envoie un fichier d'un bloc, sans dire où en est l'envoi. L'envoi d'une pièce jointe est donc écrit à la main dans `services/auth.rs`, à partir des types générés ([structure.md](../structure.md)). C'est le seul appel hors du client.
