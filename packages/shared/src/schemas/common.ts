import { z } from '@hono/zod-openapi';

/** Préfixe de version de toutes les routes métier. */
export const API_PREFIX = '/v1';

export const UuidSchema = z.uuid();

export const SlugSchema = z
  .string()
  .min(1)
  .max(120)
  .regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/, 'slug invalide (minuscules, chiffres et tirets)')
  .openapi({ example: 'mon-projet' });

export const ColorSchema = z
  .string()
  .regex(/^#[0-9a-fA-F]{6}$/, 'couleur hexadécimale attendue (#RRGGBB)')
  .openapi({ example: '#3b82f6' });

export const LanguageCodeSchema = z
  .string()
  .min(2)
  .max(10)
  .regex(/^[a-z]{2}(?:-[A-Z]{2})?$/, 'code de langue invalide')
  .openapi({ example: 'fr' });

/** Horodatage ISO 8601 avec fuseau. */
export const DateTimeSchema = z.iso
  .datetime({ offset: true })
  .openapi({ example: '2026-12-15T10:00:00.000Z' });

/** Date calendaire ISO 8601 (AAAA-MM-JJ). */
export const DateSchema = z.iso.date().openapi({ example: '2026-12-15' });

export const UrlSchema = z.url().max(2048);

export const PositionSchema = z.int().min(0);

export const ErrorSchema = z
  .object({
    error: z.object({
      code: z.string().openapi({ example: 'NOT_FOUND' }),
      message: z.string(),
      issues: z.array(z.object({ path: z.string(), message: z.string() })).optional(),
    }),
  })
  .openapi('Error');

export type ApiError = z.infer<typeof ErrorSchema>;

export const IdParamsSchema = z.object({
  id: z.uuid().openapi({ param: { name: 'id', in: 'path' } }),
});

export const ProjectIdParamsSchema = z.object({
  projectId: z.uuid().openapi({ param: { name: 'projectId', in: 'path' } }),
});
