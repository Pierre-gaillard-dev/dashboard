import { z } from '@hono/zod-openapi';
import {
  ColorSchema,
  DateSchema,
  DateTimeSchema,
  LanguageCodeSchema,
  PositionSchema,
  SlugSchema,
  UrlSchema,
  UuidSchema,
} from './common.ts';

/* ───────────── Stack ───────────── */

export const StackSchema = z
  .object({
    id: UuidSchema,
    title: z.string().min(1).max(100).openapi({ example: 'TypeScript' }),
    slug: SlugSchema,
    color: ColorSchema,
  })
  .openapi('Stack');

export const StackCreateSchema = StackSchema.omit({ id: true }).openapi('StackCreate');
export const StackUpdateSchema = StackCreateSchema.partial().openapi('StackUpdate');

export type Stack = z.infer<typeof StackSchema>;
export type StackCreate = z.infer<typeof StackCreateSchema>;
export type StackUpdate = z.infer<typeof StackUpdateSchema>;

/* ───────────── Project ───────────── */

export const ProjectTranslationSchema = z
  .object({
    languageCode: LanguageCodeSchema,
    slug: SlugSchema,
    title: z.string().min(1).max(200),
    metaTitle: z.string().min(1).max(200).nullable(),
    metaDescription: z.string().min(1).max(500).nullable(),
  })
  .openapi('ProjectTranslation');

export const ProjectSchema = z
  .object({
    id: UuidSchema,
    coverUrl: UrlSchema.nullable(),
    githubUrl: UrlSchema.nullable(),
    prodUrl: UrlSchema.nullable(),
    isPublic: z.boolean(),
    isFeatured: z.boolean(),
    position: PositionSchema,
    startDate: DateSchema.nullable(),
    endDate: DateSchema.nullable(),
    stackIds: z.array(UuidSchema),
    translations: z.array(ProjectTranslationSchema),
    createdAt: DateTimeSchema,
    updatedAt: DateTimeSchema,
  })
  .openapi('Project');

/**
 * Création : le nom saisi remplit le titre (et le slug généré) de chaque langue disponible.
 * Le projet est créé privé (isPublic = false).
 */
export const ProjectCreateSchema = z
  .object({
    name: z.string().trim().min(1).max(200).openapi({ example: 'Dashboard Overkill' }),
    coverUrl: UrlSchema.nullable().optional(),
    githubUrl: UrlSchema.nullable().optional(),
    prodUrl: UrlSchema.nullable().optional(),
    isFeatured: z.boolean().optional(),
    startDate: DateSchema.nullable().optional(),
    endDate: DateSchema.nullable().optional(),
    stackIds: z.array(UuidSchema).optional(),
  })
  .openapi('ProjectCreate');

/** Passer isPublic à true exige des meta remplies dans toutes les traductions (sinon 422). */
export const ProjectUpdateSchema = z
  .object({
    coverUrl: UrlSchema.nullable(),
    githubUrl: UrlSchema.nullable(),
    prodUrl: UrlSchema.nullable(),
    isPublic: z.boolean(),
    isFeatured: z.boolean(),
    position: PositionSchema,
    startDate: DateSchema.nullable(),
    endDate: DateSchema.nullable(),
    stackIds: z.array(UuidSchema),
  })
  .partial()
  .openapi('ProjectUpdate');

export const ProjectTranslationUpsertSchema = ProjectTranslationSchema.omit({ languageCode: true })
  .extend({
    metaTitle: z.string().min(1).max(200).nullable().optional(),
    metaDescription: z.string().min(1).max(500).nullable().optional(),
  })
  .openapi('ProjectTranslationUpsert');

export const ProjectTranslationParamsSchema = z.object({
  id: z.uuid().openapi({ param: { name: 'id', in: 'path' } }),
  languageCode: LanguageCodeSchema.openapi({ param: { name: 'languageCode', in: 'path' } }),
});

export type ProjectTranslation = z.infer<typeof ProjectTranslationSchema>;
export type Project = z.infer<typeof ProjectSchema>;
export type ProjectCreate = z.infer<typeof ProjectCreateSchema>;
export type ProjectUpdate = z.infer<typeof ProjectUpdateSchema>;
export type ProjectTranslationUpsert = z.infer<typeof ProjectTranslationUpsertSchema>;
