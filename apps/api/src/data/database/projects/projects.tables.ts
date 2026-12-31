import {
  boolean,
  date,
  integer,
  pgEnum,
  pgTable,
  primaryKey,
  text,
  timestamp,
  unique,
  uuid,
  varchar,
} from 'drizzle-orm/pg-core';
import { PROJECT_BLOC_KINDS, PROJECT_COLORS } from '@dashboard/shared';
import { language } from '../core/core.tables.ts';

/* TableGroup projects */

const timestamps = {
  createdAt: timestamp({ withTimezone: true }).notNull().defaultNow(),
  updatedAt: timestamp({ withTimezone: true })
    .notNull()
    .defaultNow()
    .$onUpdate(() => new Date()),
};

export const projectColor = pgEnum('project_color', PROJECT_COLORS);

export const project = pgTable('project', {
  id: uuid().primaryKey().defaultRandom(),
  color: projectColor().notNull().default('blue'),
  coverUrl: varchar({ length: 2048 }),
  githubUrl: varchar({ length: 2048 }),
  prodUrl: varchar({ length: 2048 }),
  isPublic: boolean().notNull().default(false),
  isFeatured: boolean().notNull().default(false),
  position: integer().notNull(),
  startDate: date({ mode: 'string' }),
  endDate: date({ mode: 'string' }),
  /** Renseignée : le projet est supprimé, et récupérable jusqu'à son effacement. */
  deletedAt: timestamp({ withTimezone: true }),
  ...timestamps,
});

/** meta_* nullable : obligatoires seulement pour publier (contrôle côté API). */
export const txProject = pgTable(
  'tx_project',
  {
    projectId: uuid()
      .notNull()
      .references(() => project.id, { onDelete: 'cascade' }),
    languageCode: varchar({ length: 10 })
      .notNull()
      .references(() => language.code),
    slug: varchar({ length: 120 }).notNull(),
    title: varchar({ length: 200 }).notNull(),
    metaTitle: varchar({ length: 200 }),
    metaDescription: varchar({ length: 500 }),
  },
  (t) => [primaryKey({ columns: [t.projectId, t.languageCode] }), unique().on(t.languageCode, t.slug)],
);

/** `carousel` : pas encore pris en charge (gestion des médias à concevoir). */
export const projectBlocKind = pgEnum('project_bloc_kind', PROJECT_BLOC_KINDS);

export const projectBloc = pgTable(
  'project_bloc',
  {
    id: uuid().primaryKey().defaultRandom(),
    position: integer().notNull(),
    kind: projectBlocKind().notNull(),
    integrationUrl: varchar({ length: 2048 }),
    projectId: uuid()
      .notNull()
      .references(() => project.id, { onDelete: 'cascade' }),
    ...timestamps,
  },
  (t) => [unique().on(t.projectId, t.position)],
);

export const txProjectBloc = pgTable(
  'tx_project_bloc',
  {
    projectBlocId: uuid()
      .notNull()
      .references(() => projectBloc.id, { onDelete: 'cascade' }),
    languageCode: varchar({ length: 10 })
      .notNull()
      .references(() => language.code),
    title: varchar({ length: 200 }).notNull(),
    content: text().notNull(),
  },
  (t) => [primaryKey({ columns: [t.projectBlocId, t.languageCode] })],
);

export const stack = pgTable('stack', {
  id: uuid().primaryKey().defaultRandom(),
  title: varchar({ length: 100 }).notNull(),
  slug: varchar({ length: 120 }).notNull().unique(),
  color: varchar({ length: 7 }).notNull(),
});

export const projectStack = pgTable(
  'project_stack',
  {
    projectId: uuid()
      .notNull()
      .references(() => project.id, { onDelete: 'cascade' }),
    stackId: uuid()
      .notNull()
      .references(() => stack.id, { onDelete: 'cascade' }),
  },
  (t) => [primaryKey({ columns: [t.projectId, t.stackId] })],
);
