import { createRoute, z } from '@hono/zod-openapi';
import { API_PREFIX } from '../schemas/common.ts';
import { HealthSchema, LanguageSchema } from '../schemas/core.ts';
import { jsonContent } from './helpers.ts';

export const healthRoute = createRoute({
  operationId: 'getHealth',
  method: 'get',
  path: '/health',
  tags: ['core'],
  summary: 'État de l’API',
  security: [],
  responses: { 200: jsonContent(HealthSchema, 'L’API répond') },
});

export const listLanguagesRoute = createRoute({
  operationId: 'listLanguages',
  method: 'get',
  path: `${API_PREFIX}/languages`,
  tags: ['core'],
  summary: 'Lister les langues disponibles',
  responses: { 200: jsonContent(z.array(LanguageSchema), 'Langues') },
});
