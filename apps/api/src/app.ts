import { Scalar } from '@scalar/hono-api-reference';
import { openApiDocument, type ApiError } from '@dashboard/shared';
import { coreRoutes } from './features/core/core.ts';
import { projectsRoutes } from './features/projects/projects.ts';
import { stacksRoutes } from './features/projects/stacks.ts';
import { labelsRoutes } from './features/tickets/labels.ts';
import { statusesRoutes } from './features/tickets/statuses.ts';
import { ticketsRoutes } from './features/tickets/tickets.ts';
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

  app
    .route('/', coreRoutes(deps))
    .route('/', stacksRoutes(deps))
    .route('/', projectsRoutes(deps))
    .route('/', statusesRoutes(deps))
    .route('/', labelsRoutes(deps))
    .route('/', ticketsRoutes(deps));

  if (deps.config.apiDocsEnabled) {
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
