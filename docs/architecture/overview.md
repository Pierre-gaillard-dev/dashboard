# Vue d'ensemble

## Composants

```
                         ┌──────────────────────────┐
                         │       PostgreSQL         │
                         │   (schéma unique public) │
                         └────────────▲─────────────┘
                                      │ SQL
                         ┌────────────┴─────────────┐        ┌──────────────┐
                         │   API centrale (apps/api)│◄──────►│  LLM externe │
                         │  Node.js + TS strict     │ tools  │ (Mistral,    │
                         │  + chatbot / MCP         │        │ Gemini, Groq)│
                         └─▲──────▲──────▲──────▲───┘        └──────────────┘
              HTTP/JSON    │      │      │      │   HTTP/JSON + X-API-Key
          (contrat OpenAPI)│      │      │      │   (lecture seule)
        ┌──────────────────┘      │      │      └─────────────────┐
┌───────┴───────┐ ┌───────────────┴┐ ┌───┴──────────────┐ ┌──────┴───────────┐
│ apps/ubuntu   │ │ apps/kotlin    │ │ apps/web         │ │ Portfolio Astro  │
│ Dashboard +   │ │ Dashboard +    │ │ Web (tiers)      │ │ (projet séparé)  │
│ Kanban natif  │ │ Kanban Android │ │ (mis de côté)    │ └──────────────────┘
└───────────────┘ └────────────────┘ └──────────────────┘
                         ┌──────────────────────────┐
                         │ apps/diagram             │──► API centrale
                         │ Éditeur de diagrammes    │
                         └──────────────────────────┘
```

## Principes

- **Une seule API, une seule base.** Tous les clients passent par l'API centrale. Aucun client n'accède directement à la base.
- **Contrat avant code.** Les clients non-TS (Kotlin, Ubuntu) ne connaissent l'API qu'à travers le [contrat OpenAPI](api-contract.md).
- **Un seul utilisateur.** Le dashboard est personnel : seul l'email du propriétaire est autorisé (voir [security/](../security/README.md)).
- **Les tiers ont un accès limité.** Les projets externes (portfolio) n'ont qu'un accès en lecture aux données publiques, avec une clé API.

## Clients de l'API

| Client          | Type           | Authentification                     | Accès                            |
| --------------- | -------------- | ------------------------------------ | -------------------------------- |
| `apps/ubuntu`   | Natif Ubuntu   | Google OAuth (propriétaire)          | Complet                          |
| `apps/kotlin`   | Natif Android  | Google OAuth (propriétaire)          | Complet                          |
| `apps/web`      | Web            | Google OAuth (tiers, droits manuels) | Selon les droits (mis de côté)   |
| `apps/diagram`  | Web            | Google OAuth (propriétaire)          | Domaine diagrammes               |
| Portfolio Astro | Projet externe | `X-API-Key`                          | Lecture seule, données publiques |
