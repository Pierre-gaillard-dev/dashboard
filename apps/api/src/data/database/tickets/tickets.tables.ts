import {
  type AnyPgColumn,
  boolean,
  index,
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
import { STATUS_CATEGORIES, TICKET_PRIORITIES } from '@dashboard/shared';
import { project } from '../projects/projects.tables.ts';

/* TableGroup tickets */

export const ticketPriority = pgEnum('ticket_priority', TICKET_PRIORITIES);

/** Sert à remplir automatiquement ticket.start_date / ticket.end_date au changement de statut. */
export const statusCategory = pgEnum('status_category', STATUS_CATEGORIES);

/** Statuts globaux (communs à tous les projets) = colonnes du Kanban. */
export const status = pgTable(
  'status',
  {
    id: uuid().primaryKey().defaultRandom(),
    slug: varchar({ length: 120 }).notNull().unique(),
    name: varchar({ length: 100 }).notNull(),
    category: statusCategory().notNull(),
    position: integer().notNull(),
    color: varchar({ length: 7 }).notNull(),
  },
  (t) => [index().on(t.position)],
);

/** Labels propres à un projet. */
export const label = pgTable(
  'label',
  {
    id: uuid().primaryKey().defaultRandom(),
    projectId: uuid()
      .notNull()
      .references(() => project.id),
    slug: varchar({ length: 120 }).notNull(),
    name: varchar({ length: 100 }).notNull(),
    color: varchar({ length: 7 }).notNull(),
  },
  (t) => [unique().on(t.projectId, t.slug)],
);

/**
 * parent_id null : ticket de premier niveau (carte du tableau).
 * parent_id renseigné : sous-ticket, affiché replié dans la carte du parent. Profondeur illimitée.
 */
export const ticket = pgTable(
  'ticket',
  {
    id: uuid().primaryKey().defaultRandom(),
    name: varchar({ length: 300 }).notNull(),
    body: text(),
    priority: ticketPriority(),
    position: integer().notNull(),
    startDate: timestamp({ withTimezone: true }),
    endDate: timestamp({ withTimezone: true }),
    isArchived: boolean().notNull().default(false),
    projectId: uuid()
      .notNull()
      .references(() => project.id),
    parentId: uuid().references((): AnyPgColumn => ticket.id, { onDelete: 'cascade' }),
    statusId: uuid()
      .notNull()
      .references(() => status.id),
    createdAt: timestamp({ withTimezone: true }).notNull().defaultNow(),
    updatedAt: timestamp({ withTimezone: true })
      .notNull()
      .defaultNow()
      .$onUpdate(() => new Date()),
  },
  (t) => [index().on(t.projectId, t.statusId), index().on(t.parentId)],
);

export const ticketLabel = pgTable(
  'ticket_label',
  {
    ticketId: uuid()
      .notNull()
      .references(() => ticket.id, { onDelete: 'cascade' }),
    labelId: uuid()
      .notNull()
      .references(() => label.id, { onDelete: 'cascade' }),
  },
  (t) => [primaryKey({ columns: [t.ticketId, t.labelId] })],
);

/** Le binaire est sur le disque local (ATTACHMENTS_DIR) ; storage_key = chemin relatif. */
export const ticketAttachment = pgTable('ticket_attachment', {
  id: uuid().primaryKey().defaultRandom(),
  ticketId: uuid()
    .notNull()
    .references(() => ticket.id, { onDelete: 'cascade' }),
  fileName: varchar({ length: 255 }).notNull(),
  mimeType: varchar({ length: 255 }).notNull(),
  sizeBytes: integer().notNull(),
  storageKey: varchar({ length: 1024 }).notNull().unique(),
  createdAt: timestamp({ withTimezone: true }).notNull().defaultNow(),
  /** Retirée du ticket à cette date : récupérable un temps, puis effacée avec son fichier. */
  removedAt: timestamp({ withTimezone: true }),
});
