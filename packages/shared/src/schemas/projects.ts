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

/**
 * Couleurs d'un projet, dans l'ordre où elles sont proposées. Chaque nom désigne une palette
 * (planète, fond d'image) que les clients dessinent.
 */
export const PROJECT_COLORS = ['blue', 'copper', 'teal', 'pink', 'purple', 'olive', 'grey'] as const;
export const ProjectColorSchema = z.enum(PROJECT_COLORS).openapi('ProjectColor');

export const ProjectSchema = z
  .object({
    id: UuidSchema,
    color: ProjectColorSchema,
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

/** Un projet supprimé reste récupérable ce nombre de jours, puis il est effacé pour de bon. */
export const PROJECT_RETENTION_DAYS = 30;

/** Projet supprimé, encore récupérable. */
export const DeletedProjectSchema = ProjectSchema.extend({
  deletedAt: DateTimeSchema.openapi({ description: 'Date de la suppression' }),
  purgeAt: DateTimeSchema.openapi({ description: 'Date de l’effacement définitif' }),
}).openapi('DeletedProject');

/**
 * Création : le nom saisi remplit le titre (et le slug généré) de chaque langue disponible.
 * Le projet est créé privé (isPublic = false). Sans couleur, il est bleu.
 */
export const ProjectCreateSchema = z
  .object({
    name: z.string().trim().min(1).max(200).openapi({ example: 'Dashboard Overkill' }),
    color: ProjectColorSchema.optional(),
    coverUrl: UrlSchema.nullable().optional(),
    githubUrl: UrlSchema.nullable().optional(),
    prodUrl: UrlSchema.nullable().optional(),
    isFeatured: z.boolean().optional(),
    startDate: DateSchema.nullable().optional(),
    endDate: DateSchema.nullable().optional(),
    stackIds: z.array(UuidSchema).optional(),
  })
  .openapi('ProjectCreate');

/**
 * Passer isPublic à true exige au moins une traduction complète (metaTitle et metaDescription), sinon 422.
 * L'ordre se change avec /move.
 */
export const ProjectUpdateSchema = z
  .object({
    color: ProjectColorSchema,
    coverUrl: UrlSchema.nullable(),
    githubUrl: UrlSchema.nullable(),
    prodUrl: UrlSchema.nullable(),
    isPublic: z.boolean(),
    isFeatured: z.boolean(),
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

/**
 * Terminer un projet : sa date de fin et, au choix, ses tickets encore ouverts archivés d'un coup.
 * Un ticket ouvert est un ticket de premier niveau, non archivé, à faire ou en cours.
 */
export const ProjectFinishSchema = z
  .object({
    endDate: DateSchema,
    archiveOpenTickets: z.boolean().openapi({ description: 'Archiver les tickets à faire et en cours' }),
  })
  .openapi('ProjectFinish');

export const ProjectFinishedSchema = z
  .object({
    project: ProjectSchema,
    archivedTicketIds: z.array(UuidSchema).openapi({ description: 'Les tickets que cet appel a archivés' }),
  })
  .openapi('ProjectFinished');

/** Défaire la fin d'un projet : la date de fin d'avant, et les tickets à sortir des archives. */
export const ProjectReopenSchema = z
  .object({
    endDate: DateSchema.nullable(),
    ticketIds: z.array(UuidSchema).max(1000).openapi({ description: 'Tickets du projet à désarchiver' }),
  })
  .openapi('ProjectReopen');

/** Déplacement dans une liste ordonnée : index visé, borné à la taille de la liste. */
export const MoveSchema = z
  .object({ position: PositionSchema.openapi({ description: 'Index visé (0 = premier)' }) })
  .openapi('Move');

export const ProjectTranslationParamsSchema = z.object({
  id: z.uuid().openapi({ param: { name: 'id', in: 'path' } }),
  languageCode: LanguageCodeSchema.openapi({ param: { name: 'languageCode', in: 'path' } }),
});

/* ───────────── Blocs ───────────── */

export const PROJECT_BLOC_KINDS = ['text', 'carousel', 'demo', 'video'] as const;
/** `carousel` n'est pas encore pris en charge (gestion des médias à concevoir). */
export const SUPPORTED_PROJECT_BLOC_KINDS = ['text', 'demo', 'video'] as const;
/** Types de bloc qui affichent une intégration (`integrationUrl` obligatoire). */
export const EMBED_PROJECT_BLOC_KINDS = ['demo', 'video'] as const;

export const ProjectBlocKindSchema = z.enum(PROJECT_BLOC_KINDS).openapi('ProjectBlocKind');

export const ProjectBlocTranslationSchema = z
  .object({
    languageCode: LanguageCodeSchema,
    title: z.string().min(1).max(200),
    content: z.string().min(1).max(100_000),
  })
  .openapi('ProjectBlocTranslation');

export const ProjectBlocSchema = z
  .object({
    id: UuidSchema,
    projectId: UuidSchema,
    kind: ProjectBlocKindSchema,
    position: PositionSchema,
    integrationUrl: UrlSchema.nullable(),
    translations: z.array(ProjectBlocTranslationSchema),
    createdAt: DateTimeSchema,
    updatedAt: DateTimeSchema,
  })
  .openapi('ProjectBloc');

const blocCreateBase = {
  /** Absente : ajouté en fin de liste. */
  position: PositionSchema.optional(),
  /** Une seule traduction suffit, les autres s'ajoutent ensuite. */
  translations: z.array(ProjectBlocTranslationSchema).min(1),
};

/** Création : `text` sans intégration ; `demo` et `video` avec `integrationUrl`. `carousel` refusé. */
export const ProjectBlocCreateSchema = z
  .discriminatedUnion('kind', [
    z.object({ kind: z.literal('text'), ...blocCreateBase }),
    z.object({ kind: z.enum(EMBED_PROJECT_BLOC_KINDS), integrationUrl: UrlSchema, ...blocCreateBase }),
  ])
  .openapi('ProjectBlocCreate');

/** Seuls les blocs `demo` et `video` ont une intégration modifiable. */
export const ProjectBlocUpdateSchema = z
  .object({ integrationUrl: UrlSchema })
  .partial()
  .openapi('ProjectBlocUpdate');

export const ProjectBlocTranslationUpsertSchema = ProjectBlocTranslationSchema.omit({
  languageCode: true,
}).openapi('ProjectBlocTranslationUpsert');

/** Détail d'un projet : le projet et ses blocs ordonnés. */
export const ProjectDetailSchema = ProjectSchema.extend({ blocs: z.array(ProjectBlocSchema) }).openapi(
  'ProjectDetail',
);

export type ProjectBlocKind = z.infer<typeof ProjectBlocKindSchema>;
export type ProjectBlocTranslation = z.infer<typeof ProjectBlocTranslationSchema>;
export type ProjectBloc = z.infer<typeof ProjectBlocSchema>;
export type ProjectBlocCreate = z.infer<typeof ProjectBlocCreateSchema>;
export type ProjectBlocUpdate = z.infer<typeof ProjectBlocUpdateSchema>;
export type ProjectBlocTranslationUpsert = z.infer<typeof ProjectBlocTranslationUpsertSchema>;
export type ProjectDetail = z.infer<typeof ProjectDetailSchema>;
export type Move = z.infer<typeof MoveSchema>;

export type ProjectTranslation = z.infer<typeof ProjectTranslationSchema>;
export type ProjectColor = z.infer<typeof ProjectColorSchema>;
export type Project = z.infer<typeof ProjectSchema>;
export type DeletedProject = z.infer<typeof DeletedProjectSchema>;
export type ProjectCreate = z.infer<typeof ProjectCreateSchema>;
export type ProjectUpdate = z.infer<typeof ProjectUpdateSchema>;
export type ProjectFinish = z.infer<typeof ProjectFinishSchema>;
export type ProjectFinished = z.infer<typeof ProjectFinishedSchema>;
export type ProjectReopen = z.infer<typeof ProjectReopenSchema>;
export type ProjectTranslationUpsert = z.infer<typeof ProjectTranslationUpsertSchema>;
