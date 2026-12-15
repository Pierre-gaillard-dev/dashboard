import type { OpenAPIHono } from '@hono/zod-openapi';
import * as authRoutes from './routes/auth.ts';
import * as coreRoutes from './routes/core.ts';
import * as projectsRoutes from './routes/projects.ts';
import * as ticketsRoutes from './routes/tickets.ts';

export * from './schemas/common.ts';
export * from './schemas/core.ts';
export * from './schemas/auth.ts';
export * from './schemas/projects.ts';
export * from './schemas/tickets.ts';
export * from './schemas/diagrams.ts';

export * from './routes/core.ts';
export * from './routes/auth.ts';
export * from './routes/projects.ts';
export * from './routes/tickets.ts';

/** Toutes les routes du contrat, pour la génération d'OpenAPI. */
export const allRoutes = [
  ...Object.values(coreRoutes),
  ...Object.values(authRoutes),
  ...Object.values(projectsRoutes),
  ...Object.values(ticketsRoutes),
];

/**
 * Routes accessibles sans authentification (déclarées avec `security: []`).
 * Toutes les autres exigent un access token (en-tête Bearer ou cookie access_token).
 */
export const publicRoutes = allRoutes.filter(
  (route) => 'security' in route && Array.isArray(route.security) && route.security.length === 0,
);

/** Noms des cookies posés pour le web. */
export const AUTH_COOKIES = { accessToken: 'access_token', refreshToken: 'refresh_token' } as const;

/** Déclare les schémas d'authentification dans un registre OpenAPI. */
export const registerSecuritySchemes = (registry: OpenAPIHono['openAPIRegistry']) => {
  registry.registerComponent('securitySchemes', 'bearerAuth', {
    type: 'http',
    scheme: 'bearer',
    bearerFormat: 'JWT',
    description: 'Apps natives : access token renvoyé par /v1/auth/google/token ou /v1/auth/refresh.',
  });
  registry.registerComponent('securitySchemes', 'cookieAuth', {
    type: 'apiKey',
    in: 'cookie',
    name: AUTH_COOKIES.accessToken,
    description: 'Web : cookie HttpOnly posé après la connexion Google.',
  });
};

/** En-tête commun du document OpenAPI (génération du fichier et route /openapi.json). */
export const openApiDocument = {
  openapi: '3.1.0',
  info: {
    title: 'Dashboard Overkill API',
    version: '1.0.0',
    description:
      'API centrale du Dashboard Overkill. Contrat généré depuis les schémas Zod de @dashboard/shared. ' +
      'Sauf mention contraire (security: []), les routes exigent une session : réponse 401 sinon.',
  },
  security: [{ bearerAuth: [] }, { cookieAuth: [] }],
};
