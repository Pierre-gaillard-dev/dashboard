import { z } from '@hono/zod-openapi';
import { DateTimeSchema, UuidSchema } from './common.ts';

// Schémas du domaine diagrammes. Les routes viendront avec apps/diagram.

export const DIAGRAM_TYPES = ['dbml', 'freeform'] as const;
export const DiagramTypeSchema = z.enum(DIAGRAM_TYPES).openapi('DiagramType');

export const DIAGRAM_SOURCES = ['github', 'database'] as const;
export const DiagramSourceSchema = z.enum(DIAGRAM_SOURCES).openapi('DiagramSource');

/** Positionnement des éléments : identifiant de l'élément → coordonnées. */
export const DiagramLayoutSchema = z
  .record(z.string(), z.object({ x: z.number(), y: z.number() }).catchall(z.unknown()))
  .openapi('DiagramLayout');

const DiagramBaseSchema = z.object({
  id: UuidSchema,
  title: z.string().min(1).max(200),
  type: DiagramTypeSchema,
  projectId: UuidSchema.nullable(),
  layoutMetadata: DiagramLayoutSchema.nullable(),
  createdAt: DateTimeSchema,
  updatedAt: DateTimeSchema,
});

export const DiagramSchema = z
  .discriminatedUnion('source', [
    DiagramBaseSchema.extend({
      source: z.literal('github'),
      githubRepo: z.string().regex(/^[\w.-]+\/[\w.-]+$/, 'format owner/repo attendu'),
      githubPath: z.string().min(1),
      githubBranch: z.string().min(1),
      githubActivePr: z.int().positive().nullable(),
    }),
    DiagramBaseSchema.extend({
      source: z.literal('database'),
      rawContent: z.string(),
    }),
  ])
  .openapi('Diagram');

export type DiagramType = z.infer<typeof DiagramTypeSchema>;
export type DiagramSource = z.infer<typeof DiagramSourceSchema>;
export type DiagramLayout = z.infer<typeof DiagramLayoutSchema>;
export type Diagram = z.infer<typeof DiagramSchema>;
