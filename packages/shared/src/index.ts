import * as coreRoutes from './routes/core.ts';
import * as projectsRoutes from './routes/projects.ts';
import * as ticketsRoutes from './routes/tickets.ts';

export * from './schemas/common.ts';
export * from './schemas/core.ts';
export * from './schemas/projects.ts';
export * from './schemas/tickets.ts';
export * from './schemas/diagrams.ts';

export * from './routes/core.ts';
export * from './routes/projects.ts';
export * from './routes/tickets.ts';

/** Toutes les routes du contrat, pour la génération d'OpenAPI. */
export const allRoutes = [
  ...Object.values(coreRoutes),
  ...Object.values(projectsRoutes),
  ...Object.values(ticketsRoutes),
];

/** En-tête commun du document OpenAPI (génération du fichier et route /openapi.json). */
export const openApiDocument = {
  openapi: '3.1.0',
  info: {
    title: 'Dashboard Overkill API',
    version: '1.0.0',
    description:
      'API centrale du Dashboard Overkill. Contrat généré depuis les schémas Zod de @dashboard/shared.',
  },
} as const;
