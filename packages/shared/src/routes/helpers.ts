import type { z } from '@hono/zod-openapi';
import { ErrorSchema } from '../schemas/common.ts';

export const jsonContent = <T extends z.ZodType>(schema: T, description: string) => ({
  content: { 'application/json': { schema } },
  description,
});

export const jsonBody = <T extends z.ZodType>(schema: T) => ({
  content: { 'application/json': { schema } },
  required: true,
});

const error = (description: string) => jsonContent(ErrorSchema, description);

export const errors = {
  400: error('Requête invalide'),
  404: error('Ressource introuvable'),
  409: error('Conflit avec l’état actuel (doublon, ressource utilisée…)'),
  413: error('Corps de la requête trop lourd'),
  415: error('Type de corps non pris en charge'),
  422: error('Règle métier non respectée'),
} as const;

export const noContent = { description: 'Succès, sans contenu' } as const;
