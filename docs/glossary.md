# Glossaire

| Terme | Définition |
| --- | --- |
| **API centrale** | Le backend Node.js (`apps/api`). C'est le seul point d'accès à la base de données. |
| **Propriétaire** | L'unique utilisateur authentifié du dashboard (email en whitelist). |
| **Projet externe** | Une application tierce qui consomme l'API en lecture seule avec une clé API (ex. le portfolio). |
| **Contrat OpenAPI** | La spécification `openapi.json` / `openapi.yaml` qui décrit l'API. C'est la seule interface entre le backend et les apps natives. |
| **Domaine** | Un groupe de tables cohérent (`TableGroup` en DBML) : projets, tickets, diagrammes. |
| **Table `Tx_*`** | Une table de traduction, avec une clé primaire composée (`<entité>_id`, `language_code`). |
| **Bloc** | Une unité de contenu d'un projet affichée dans le portfolio (`Project_bloc`). |
| **DBML** | Database Markup Language : un format texte pour décrire un schéma de base de données. |
| **Freeform** | Un diagramme libre (MCD, MPD, cas d'utilisation…), par opposition à un diagramme DBML. |
| **MCP** | Model Context Protocol : un protocole qui expose des outils à un LLM. |
| **DnD** | Drag and drop (glisser-déposer). |
