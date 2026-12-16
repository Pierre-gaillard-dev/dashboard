import { z } from '@hono/zod-openapi';
import {
  API_PREFIX,
  ColorSchema,
  DateSchema,
  LanguageCodeSchema,
  SlugSchema,
  UrlSchema,
  UuidSchema,
} from './common.ts';
import { ProjectBlocKindSchema } from './projects.ts';

/**
 * Routes des projets externes : `/v1/external/<consommateur>/...`.
 * Elles n'utilisent pas la session du propriétaire mais une clé propre au consommateur (`X-API-Key`).
 */
export const EXTERNAL_PREFIX = `${API_PREFIX}/external`;
export const PORTFOLIO_PREFIX = `${EXTERNAL_PREFIX}/portfolio`;
export const API_KEY_HEADER = 'X-API-Key';

export const PortfolioLangQuerySchema = z.object({
  lang: LanguageCodeSchema.optional().openapi({
    param: { name: 'lang', in: 'query' },
    description: 'Langue du contenu. Par défaut : la langue par défaut de l’API.',
  }),
});

export const PortfolioSlugParamsSchema = z.object({
  slug: SlugSchema.openapi({ param: { name: 'slug', in: 'path' } }),
});

export const PortfolioStackSchema = z
  .object({ title: z.string(), slug: SlugSchema, color: ColorSchema })
  .openapi('PortfolioStack');

/** Projet public, traduit dans la langue demandée. */
export const PortfolioProjectSummarySchema = z
  .object({
    id: UuidSchema,
    languageCode: LanguageCodeSchema,
    slug: SlugSchema,
    title: z.string(),
    metaTitle: z.string(),
    metaDescription: z.string(),
    coverUrl: UrlSchema.nullable(),
    githubUrl: UrlSchema.nullable(),
    prodUrl: UrlSchema.nullable(),
    isFeatured: z.boolean(),
    position: z.int(),
    startDate: DateSchema.nullable(),
    endDate: DateSchema.nullable(),
    stacks: z.array(PortfolioStackSchema),
  })
  .openapi('PortfolioProjectSummary');

export const PortfolioBlocSchema = z
  .object({
    id: UuidSchema,
    kind: ProjectBlocKindSchema,
    integrationUrl: UrlSchema.nullable(),
    title: z.string(),
    content: z.string(),
  })
  .openapi('PortfolioBloc');

/** Autre langue dans laquelle le projet est publié (liens hreflang). */
export const PortfolioAlternateSchema = z
  .object({ languageCode: LanguageCodeSchema, slug: SlugSchema })
  .openapi('PortfolioAlternate');

export const PortfolioProjectSchema = PortfolioProjectSummarySchema.extend({
  blocs: z.array(PortfolioBlocSchema),
  alternates: z.array(PortfolioAlternateSchema),
}).openapi('PortfolioProject');

export type PortfolioStack = z.infer<typeof PortfolioStackSchema>;
export type PortfolioProjectSummary = z.infer<typeof PortfolioProjectSummarySchema>;
export type PortfolioBloc = z.infer<typeof PortfolioBlocSchema>;
export type PortfolioAlternate = z.infer<typeof PortfolioAlternateSchema>;
export type PortfolioProject = z.infer<typeof PortfolioProjectSchema>;
