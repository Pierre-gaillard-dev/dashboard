# Décisions techniques de l'API

Les décisions propres à `apps/api`. Les décisions transverses sont dans [docs/decisions/](../../../../docs/decisions/README.md).

| #                                                | Décision                                                   | Statut  |
| ------------------------------------------------ | ---------------------------------------------------------- | ------- |
| [0001](0001-hono-zod-openapi.md)                 | Hono + `@hono/zod-openapi`                                 | Accepté |
| [0002](0002-drizzle.md)                          | Drizzle ORM, DBML généré depuis Drizzle                    | Accepté |
| [0003](0003-auth-arctic-sessions.md)             | arctic + sessions maison (JWT court + refresh token hashé) | Accepté |
| [0004](0004-verification-session-par-requete.md) | Vérifier la session en base à chaque requête               | Accepté |
