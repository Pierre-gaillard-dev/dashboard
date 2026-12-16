import { Scalar } from '@scalar/hono-api-reference';
import { openApiDocument, registerSecuritySchemes, type ApiError } from '@dashboard/shared';
import { requireAuth } from './features/auth/auth.middleware.ts';
import { authRoutes } from './features/auth/auth.routes.ts';
import { coreRoutes } from './features/core/core.routes.ts';
import { projectsRoutes } from './features/projects/projects.routes.ts';
import { ticketsRoutes } from './features/tickets/tickets.routes.ts';
import type { Deps } from './lib/deps.ts';
import { AppError } from './lib/errors.ts';
import { createRouter } from './lib/router.ts';

/** Construit l'application Hono. Les chemins (/v1/...) sont portés par les routes du contrat. */
export const createApp = (deps: Deps) => {
  const app = createRouter();

  app.use(async (c, next) => {
    const start = performance.now();
    await next();
    deps.logger.info(
      {
        method: c.req.method,
        path: c.req.path,
        status: c.res.status,
        ms: Math.round(performance.now() - start),
      },
      'request',
    );
  });

  // Toutes les routes /v1 exigent une session, sauf les routes publiques du contrat.
  app.use('/v1/*', requireAuth(deps));

  app
    .route('/', coreRoutes(deps))
    .route('/', authRoutes(deps))
    .route('/', projectsRoutes(deps))
    .route('/', ticketsRoutes(deps));

  if (deps.config.apiDocsEnabled) {
    registerSecuritySchemes(app.openAPIRegistry);
    app.doc31('/openapi.json', openApiDocument);
    app.get('/docs', Scalar({ url: '/openapi.json', pageTitle: openApiDocument.info.title }));
  }

  app.notFound((c) => c.json<ApiError>({ error: { code: 'NOT_FOUND', message: 'Route inconnue' } }, 404));

  app.onError((error, c) => {
    if (error instanceof AppError) {
      return c.json<ApiError>({ error: { code: error.code, message: error.message } }, error.status);
    }
    deps.logger.error({ err: error, method: c.req.method, path: c.req.path }, 'unhandled error');
    return c.json<ApiError>({ error: { code: 'INTERNAL_ERROR', message: 'Erreur interne' } }, 500);
  });

  return app;
};
