# Assistant IA (chatbot + MCP)

> **Statut : hypothétique.** Simple piste, sans conception pour l'instant. Rien à implémenter et aucune table à prévoir.

## Idée

Un chatbot qui permettrait d'**interroger et de modifier** les tickets et la documentation des projets en langage naturel.

## Pistes envisagées

- LLM externe (Mistral, Gemini, Groq…).
- Pour éviter d'envoyer toute la base au LLM, on lui donnerait des **outils prédéfinis**, via **MCP** ou du **function calling**. Exemples : `search_tickets`, `update_ticket_status`, `get_project_documentation`.
- Le backend exécuterait lui-même les appels d'outils, avec des requêtes SQL paramétrées. Le LLM n'écrirait jamais de SQL libre.

## Questions à traiter le jour où le sujet est lancé

- Le fournisseur LLM, et MCP ou function calling.
- La source de la « documentation projet ».
- La conservation des conversations.
- La confirmation des actions d'écriture.
- L'emplacement de l'interface de chat.
