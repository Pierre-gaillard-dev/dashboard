# apps/kotlin — App native Android (Kotlin)

Interface native principale (dashboard + Kanban) sur Android.

> Doc transverse : [docs/](../../docs/README.md). Feature principale : [kanban](../../docs/features/kanban.md).

## Points clés

- Build avec **Gradle**, **hors du workspace pnpm**.
- Communique avec `apps/api` **uniquement** par HTTP/JSON, selon le [contrat OpenAPI](../../docs/architecture/api-contract.md). Aucun code partagé avec le backend.
- Token stocké avec `EncryptedSharedPreferences` / Android Keystore ([tokens](../../docs/security/tokens.md)).

## À définir

Framework UI (Jetpack Compose ?), client HTTP / génération depuis OpenAPI, version minimale d'Android, distribution.
