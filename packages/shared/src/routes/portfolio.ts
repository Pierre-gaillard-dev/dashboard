import { createRoute, z } from '@hono/zod-openapi';
import { ErrorSchema } from '../schemas/common.ts';
import {
  PORTFOLIO_PREFIX,
  PortfolioLangQuerySchema,
  PortfolioProjectSchema,
  PortfolioProjectSummarySchema,
  PortfolioSlugParamsSchema,
} from '../schemas/portfolio.ts';
import { errors, jsonContent } from './helpers.ts';

/** Clé du portfolio, et non la session du propriétaire. */
const security = [{ portfolioApiKey: [] }];

const keyErrors = {
  401: jsonContent(ErrorSchema, 'Clé X-API-Key absente ou invalide'),
  503: jsonContent(ErrorSchema, 'Accès du portfolio non configuré (PORTFOLIO_API_KEY)'),
};

export const listPortfolioProjectsRoute = createRoute({
  operationId: 'listPortfolioProjects',
  method: 'get',
  path: `${PORTFOLIO_PREFIX}/projects`,
  tags: ['portfolio'],
  summary: 'Projets publiés dans une langue',
  description:
    'Projets publics ayant une traduction complète (metaTitle et metaDescription) dans la langue demandée, triés par position.',
  security,
  request: { query: PortfolioLangQuerySchema },
  responses: {
    200: jsonContent(z.array(PortfolioProjectSummarySchema), 'Projets publiés'),
    400: errors[400],
    404: jsonContent(ErrorSchema, 'Langue inconnue'),
    ...keyErrors,
  },
});

export const getPortfolioProjectRoute = createRoute({
  operationId: 'getPortfolioProject',
  method: 'get',
  path: `${PORTFOLIO_PREFIX}/projects/{slug}`,
  tags: ['portfolio'],
  summary: 'Page d’un projet publié',
  description:
    'Projet identifié par son slug dans la langue demandée, avec ses blocs traduits dans cette langue et ses autres langues publiées.',
  security,
  request: { params: PortfolioSlugParamsSchema, query: PortfolioLangQuerySchema },
  responses: {
    200: jsonContent(PortfolioProjectSchema, 'Projet publié'),
    400: errors[400],
    404: errors[404],
    ...keyErrors,
  },
});
