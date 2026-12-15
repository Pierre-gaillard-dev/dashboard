# Glossaire

| Terme                   | Définition                                                                                                                                                        |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **API centrale**        | Le backend Node.js (`apps/api`). C'est le seul point d'accès à la base de données.                                                                                |
| **Propriétaire**        | L'unique utilisateur authentifié du dashboard (email en whitelist).                                                                                               |
| **Projet externe**      | Une application tierce qui consomme l'API en lecture seule avec une clé API (ex. le portfolio).                                                                   |
| **Contrat OpenAPI**     | La spécification `openapi.json` / `openapi.yaml` qui décrit l'API. C'est la seule interface entre le backend et les apps natives.                                 |
| **Domaine**             | Un groupe de tables cohérent (`TableGroup` en DBML) : projets, tickets, diagrammes.                                                                               |
| **Table `tx_*`**        | Une table de traduction, avec une clé primaire composée (`<entité>_id`, `language_code`).                                                                         |
| **Bloc**                | Une unité de contenu d'un projet affichée dans le portfolio (`project_bloc`).                                                                                     |
| **DBML**                | Database Markup Language : un format texte pour décrire un schéma de base de données.                                                                             |
| **Freeform**            | Un diagramme libre (MCD, MPD, cas d'utilisation…), par opposition à un diagramme DBML.                                                                            |
| **MCP**                 | Model Context Protocol : un protocole qui expose des outils à un LLM.                                                                                             |
| **DnD**                 | Drag and drop (glisser-déposer).                                                                                                                                  |
| **Sous-ticket**         | Un ticket avec un `parent_id`. Affiché replié dans la carte du parent, il sert de checklist. Profondeur illimitée. Seuls les tickets sans parent sont des cartes. |
| **Montée de version**   | Un ticket classique (ex. « v1.2 ») dont les tickets de la version sont les sous-tickets.                                                                          |
| **Catégorie de statut** | `todo`, `in_progress` ou `done`. Elle déclenche le remplissage automatique des dates d'un ticket.                                                                 |
| **Session**             | Une connexion d'un appareil. Stockée en base pour pouvoir la révoquer.                                                                                            |
| **Structure / layout**  | Pour un diagramme : le contenu (`raw_content` ou fichier GitHub) et le positionnement (`layout_metadata`), comme HTML et CSS.                                     |
