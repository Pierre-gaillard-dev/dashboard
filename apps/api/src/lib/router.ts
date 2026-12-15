import { OpenAPIHono } from '@hono/zod-openapi';
import type { ApiError } from '@dashboard/shared';

/** Session authentifiée, posée par le middleware d'auth sur les routes protégées. */
export interface AuthContext {
  sessionId: string;
  email: string;
}

export interface AppEnv {
  Variables: { auth: AuthContext };
}

/** Routeur Hono dont les erreurs de validation Zod ont le format d'erreur du contrat (400). */
export const createRouter = () =>
  new OpenAPIHono<AppEnv>({
    defaultHook: (result, c) => {
      if (!result.success) {
        const body: ApiError = {
          error: {
            code: 'VALIDATION_ERROR',
            message: 'Requête invalide',
            issues: result.error.issues.map((issue) => ({
              path: issue.path.map(String).join('.'),
              message: issue.message,
            })),
          },
        };
        return c.json(body, 400);
      }
      return undefined;
    },
  });
