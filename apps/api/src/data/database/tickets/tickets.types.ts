import type { label, status, ticket, ticketAttachment } from './tickets.tables.ts';

/* ───────────── Statuts ───────────── */

export type StatusRow = typeof status.$inferSelect;
export type StatusValues = Omit<typeof status.$inferInsert, 'id'>;

/* ───────────── Labels ───────────── */

export type LabelRow = typeof label.$inferSelect;
export type LabelValues = Omit<typeof label.$inferInsert, 'id' | 'projectId'>;

/* ───────────── Tickets ───────────── */

export type TicketRow = typeof ticket.$inferSelect;
export type TicketValues = Omit<typeof ticket.$inferInsert, 'id' | 'createdAt' | 'updatedAt' | 'position'>;

/** Ticket avec ses labels. */
export interface TicketRecord extends TicketRow {
  labelIds: string[];
}

export interface TicketMoveInput {
  statusId: string;
  parentId: string | null;
  /** Index visé dans la liste de destination ; absent = place actuelle, ou fin de liste si on change de liste. */
  position?: number | undefined;
  startDate: Date | null;
  endDate: Date | null;
}

/**
 * Liste ordonnée dans laquelle se trouve un ticket :
 * - sous-ticket : les enfants de son parent ;
 * - premier niveau : la colonne (projet + statut).
 */
export interface TicketContainer {
  projectId: string;
  parentId: string | null;
  statusId: string;
}

/* ───────────── Pièces jointes ───────────── */

export type AttachmentRow = typeof ticketAttachment.$inferSelect;
export type AttachmentValues = Pick<
  AttachmentRow,
  'id' | 'ticketId' | 'fileName' | 'mimeType' | 'sizeBytes' | 'storageKey'
>;
