import { sql } from 'drizzle-orm';
import { check, integer, jsonb, pgEnum, pgTable, text, timestamp, uuid, varchar } from 'drizzle-orm/pg-core';
import { DIAGRAM_SOURCES, DIAGRAM_TYPES, type DiagramLayout } from '@dashboard/shared';
import { project } from '../projects/projects.tables.ts';

/* TableGroup diagrams */

export const diagramType = pgEnum('diagram_type', DIAGRAM_TYPES);
export const diagramSource = pgEnum('diagram_source', DIAGRAM_SOURCES);

/**
 * Structure (raw_content ou fichier GitHub) séparée du positionnement (layout_metadata), comme HTML / CSS.
 * Si github_active_pr est renseigné et la PR ouverte, on lit la branche de la PR ; sinon github_branch.
 */
export const diagram = pgTable(
  'diagram',
  {
    id: uuid().primaryKey().defaultRandom(),
    title: varchar({ length: 200 }).notNull(),
    type: diagramType().notNull(),
    source: diagramSource().notNull(),
    projectId: uuid().references(() => project.id, { onDelete: 'set null' }),
    createdAt: timestamp({ withTimezone: true }).notNull().defaultNow(),
    updatedAt: timestamp({ withTimezone: true })
      .notNull()
      .defaultNow()
      .$onUpdate(() => new Date()),

    // source = github
    githubRepo: varchar({ length: 255 }),
    githubPath: varchar({ length: 1024 }),
    githubBranch: varchar({ length: 255 }),
    githubActivePr: integer(),

    // source = database
    rawContent: text(),

    // visuel
    layoutMetadata: jsonb().$type<DiagramLayout>(),
  },
  (t) => [
    check(
      'diagram_source_fields',
      sql`(${t.source} = 'github' AND ${t.githubRepo} IS NOT NULL AND ${t.githubPath} IS NOT NULL AND ${t.githubBranch} IS NOT NULL)
       OR (${t.source} = 'database' AND ${t.rawContent} IS NOT NULL)`,
    ),
  ],
);
