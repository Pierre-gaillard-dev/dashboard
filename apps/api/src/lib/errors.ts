export type ErrorStatus = 400 | 401 | 403 | 404 | 409 | 413 | 422 | 503;

/**
 * Erreur métier ou de requête, convertie en réponse JSON par le gestionnaire d'erreurs de l'app.
 * Peut être levée depuis features/ comme depuis data/.
 */
export class AppError extends Error {
  constructor(
    readonly status: ErrorStatus,
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = 'AppError';
  }
}

export const unauthenticated = (code = 'UNAUTHENTICATED', message = 'Authentification requise') =>
  new AppError(401, code, message);

export const notFound = (what: string) => new AppError(404, 'NOT_FOUND', `${what} introuvable`);

export const conflict = (code: string, message: string) => new AppError(409, code, message);

export const unprocessable = (code: string, message: string) => new AppError(422, code, message);

/* ───────────── Erreurs PostgreSQL ───────────── */

const PG_UNIQUE_VIOLATION = '23505';
const PG_FOREIGN_KEY_VIOLATION = '23503';

/** Drizzle enveloppe les erreurs du pilote : on cherche le code SQLSTATE dans la chaîne des causes. */
const pgErrorCode = (error: unknown): string | undefined => {
  let current: unknown = error;
  for (let depth = 0; depth < 5 && current instanceof Error; depth++) {
    if ('code' in current && typeof current.code === 'string') return current.code;
    current = current.cause;
  }
  return undefined;
};

export const isUniqueViolation = (error: unknown) => pgErrorCode(error) === PG_UNIQUE_VIOLATION;
export const isForeignKeyViolation = (error: unknown) => pgErrorCode(error) === PG_FOREIGN_KEY_VIOLATION;
