import { z } from '@hono/zod-openapi';
import { ColorSchema, DateTimeSchema, PositionSchema, SlugSchema, UuidSchema } from './common.ts';

/* ───────────── Status (colonnes du Kanban, globales) ───────────── */

export const STATUS_CATEGORIES = ['todo', 'in_progress', 'done'] as const;
export const StatusCategorySchema = z.enum(STATUS_CATEGORIES).openapi('StatusCategory');

export const StatusSchema = z
  .object({
    id: UuidSchema,
    slug: SlugSchema,
    name: z.string().min(1).max(100),
    category: StatusCategorySchema,
    position: PositionSchema,
    color: ColorSchema,
  })
  .openapi('Status');

/** Sans position : le statut est ajouté en dernière colonne. */
export const StatusCreateSchema = StatusSchema.omit({ id: true, position: true })
  .extend({ position: PositionSchema.optional() })
  .openapi('StatusCreate');
export const StatusUpdateSchema = StatusSchema.omit({ id: true }).partial().openapi('StatusUpdate');

export type StatusCategory = z.infer<typeof StatusCategorySchema>;
export type Status = z.infer<typeof StatusSchema>;
export type StatusCreate = z.infer<typeof StatusCreateSchema>;
export type StatusUpdate = z.infer<typeof StatusUpdateSchema>;

/* ───────────── Label (propre à un projet) ───────────── */

export const LabelSchema = z
  .object({
    id: UuidSchema,
    projectId: UuidSchema,
    slug: SlugSchema,
    name: z.string().min(1).max(100),
    color: ColorSchema,
  })
  .openapi('Label');

export const LabelCreateSchema = LabelSchema.omit({ id: true, projectId: true }).openapi('LabelCreate');
export const LabelUpdateSchema = LabelCreateSchema.partial().openapi('LabelUpdate');

export type Label = z.infer<typeof LabelSchema>;
export type LabelCreate = z.infer<typeof LabelCreateSchema>;
export type LabelUpdate = z.infer<typeof LabelUpdateSchema>;

/* ───────────── Ticket ───────────── */

export const TICKET_PRIORITIES = ['low', 'medium', 'high', 'urgent'] as const;
export const TicketPrioritySchema = z.enum(TICKET_PRIORITIES).openapi('TicketPriority');

/**
 * parentId null : ticket de premier niveau (carte du tableau).
 * parentId renseigné : sous-ticket, affiché replié dans la carte du parent. Profondeur illimitée.
 * position : ordre dans la colonne (premier niveau) ou parmi les enfants du parent.
 * startDate / endDate : remplies automatiquement au changement de statut (voir /move).
 */
export const TicketSchema = z
  .object({
    id: UuidSchema,
    projectId: UuidSchema,
    parentId: UuidSchema.nullable(),
    statusId: UuidSchema,
    name: z.string().min(1).max(300),
    body: z.string().nullable().openapi({ description: 'Markdown' }),
    priority: TicketPrioritySchema.nullable(),
    position: PositionSchema,
    startDate: DateTimeSchema.nullable(),
    endDate: DateTimeSchema.nullable(),
    isArchived: z.boolean(),
    labelIds: z.array(UuidSchema),
    createdAt: DateTimeSchema,
    updatedAt: DateTimeSchema,
  })
  .openapi('Ticket');

/** Sans statusId : premier statut de catégorie `todo`. Le ticket est ajouté en fin de liste. */
export const TicketCreateSchema = z
  .object({
    name: z.string().trim().min(1).max(300),
    body: z.string().nullable().optional(),
    priority: TicketPrioritySchema.nullable().optional(),
    statusId: UuidSchema.optional(),
    parentId: UuidSchema.nullable().optional(),
    labelIds: z.array(UuidSchema).optional(),
  })
  .openapi('TicketCreate');

/** Le statut, le parent et la position se changent uniquement via /move. */
export const TicketUpdateSchema = z
  .object({
    name: z.string().trim().min(1).max(300),
    body: z.string().nullable(),
    priority: TicketPrioritySchema.nullable(),
    isArchived: z.boolean(),
    labelIds: z.array(UuidSchema),
  })
  .partial()
  .openapi('TicketUpdate');

/**
 * Déplacement (glisser-déposer, changement de statut ou de parent).
 * - statusId : nouveau statut (met à jour startDate / endDate selon sa catégorie).
 * - parentId : nouveau parent (null = remonter en premier niveau).
 * - position : index visé dans la liste de destination (absent = fin de liste si on change de liste).
 */
export const TicketMoveSchema = z
  .object({
    statusId: UuidSchema.optional(),
    parentId: UuidSchema.nullable().optional(),
    position: PositionSchema.optional(),
  })
  .openapi('TicketMove');

export const TicketListQuerySchema = z.object({
  includeArchived: z
    .enum(['true', 'false'])
    .optional()
    .openapi({
      param: { name: 'includeArchived', in: 'query' },
      description: 'Inclure les tickets archivés',
    }),
});

/* ───────────── Pièces jointes ───────────── */

/** Une pièce jointe retirée reste récupérable ce nombre d'heures, puis l'API efface son fichier. */
export const ATTACHMENT_RETENTION_HOURS = 24;

/** Le fichier lui-même se lit sur `/attachments/{id}/content`. */
export const AttachmentSchema = z
  .object({
    id: UuidSchema,
    ticketId: UuidSchema,
    fileName: z.string().min(1).max(255).openapi({ example: 'maquette.png' }),
    mimeType: z.string().min(1).max(255).openapi({ example: 'image/png' }),
    sizeBytes: z.int().min(1).openapi({ description: 'Poids du fichier, en octets' }),
    createdAt: DateTimeSchema,
  })
  .openapi('Attachment');

/** Envoi d'un fichier (`multipart/form-data`) : une seule partie, `file`, avec son nom et son type. */
export const AttachmentUploadSchema = z
  .object({
    file: z
      .custom<File>((value) => value instanceof File, 'fichier attendu')
      .openapi({ type: 'string', format: 'binary', description: 'Le fichier à joindre' }),
  })
  .openapi('AttachmentUpload');

export type TicketPriority = z.infer<typeof TicketPrioritySchema>;
export type Ticket = z.infer<typeof TicketSchema>;
export type TicketCreate = z.infer<typeof TicketCreateSchema>;
export type TicketUpdate = z.infer<typeof TicketUpdateSchema>;
export type TicketMove = z.infer<typeof TicketMoveSchema>;
export type Attachment = z.infer<typeof AttachmentSchema>;
