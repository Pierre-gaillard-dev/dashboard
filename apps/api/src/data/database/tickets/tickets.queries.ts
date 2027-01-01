import { and, asc, eq, inArray, isNull, sql } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { withLabels } from './tickets.helpers.ts';
import { label, status, ticket, ticketAttachment } from './tickets.tables.ts';
import type { AttachmentRow, LabelRow, StatusRow, TicketRecord } from './tickets.types.ts';

/* ───────────── Statuts ───────────── */

export const listStatuses = (db: Executor): Promise<StatusRow[]> =>
  db.select().from(status).orderBy(asc(status.position), asc(status.name));

export const findStatus = async (db: Executor, id: string): Promise<StatusRow | undefined> => {
  const [row] = await db.select().from(status).where(eq(status.id, id));
  return row;
};

/** Premier statut (par position) d'une catégorie : statut par défaut d'un nouveau ticket. */
export const findFirstStatusOfCategory = async (
  db: Executor,
  category: StatusRow['category'],
): Promise<StatusRow | undefined> => {
  const [row] = await db
    .select()
    .from(status)
    .where(eq(status.category, category))
    .orderBy(asc(status.position))
    .limit(1);
  return row;
};

/* ───────────── Labels ───────────── */

export const listLabels = (db: Executor, projectId: string): Promise<LabelRow[]> =>
  db.select().from(label).where(eq(label.projectId, projectId)).orderBy(asc(label.name));

export const findLabel = async (db: Executor, id: string): Promise<LabelRow | undefined> => {
  const [row] = await db.select().from(label).where(eq(label.id, id));
  return row;
};

/** Parmi les ids donnés, ceux qui n'existent pas dans ce projet. */
export const findLabelIdsOutsideProject = async (
  db: Executor,
  projectId: string,
  ids: readonly string[],
): Promise<string[]> => {
  if (ids.length === 0) return [];
  const rows = await db
    .select({ id: label.id })
    .from(label)
    .where(and(eq(label.projectId, projectId), inArray(label.id, [...ids])));
  const found = new Set(rows.map((r) => r.id));
  return ids.filter((id) => !found.has(id));
};

/* ───────────── Tickets ───────────── */

export const listTickets = async (
  db: Executor,
  projectId: string,
  options: { includeArchived: boolean },
): Promise<TicketRecord[]> => {
  const where = options.includeArchived
    ? eq(ticket.projectId, projectId)
    : and(eq(ticket.projectId, projectId), eq(ticket.isArchived, false));
  const rows = await db
    .select()
    .from(ticket)
    .where(where)
    .orderBy(asc(ticket.position), asc(ticket.createdAt));
  return withLabels(db, rows);
};

export const findTicket = async (db: Executor, id: string): Promise<TicketRecord | undefined> => {
  const rows = await db.select().from(ticket).where(eq(ticket.id, id));
  const [record] = await withLabels(db, rows);
  return record;
};

export const ticketExists = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.select({ id: ticket.id }).from(ticket).where(eq(ticket.id, id)).limit(1);
  return rows.length > 0;
};

/** Vrai si `candidateId` est `ticketId` lui-même ou l'un de ses descendants. */
export const isSelfOrDescendant = async (
  db: Executor,
  ticketId: string,
  candidateId: string,
): Promise<boolean> => {
  if (ticketId === candidateId) return true;
  const rows = await db.execute<{ found: boolean }>(sql`
    WITH RECURSIVE ancestors AS (
      SELECT ${ticket.id} AS id, ${ticket.parentId} AS parent_id FROM ${ticket} WHERE ${ticket.id} = ${candidateId}
      UNION
      SELECT t.id, t.parent_id FROM ${ticket} t JOIN ancestors a ON t.id = a.parent_id
    )
    SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = ${ticketId}) AS found
  `);
  return rows[0]?.found === true;
};

/* ───────────── Pièces jointes ───────────── */

/** Les pièces jointes d'un ticket, sans celles qui sont retirées, de la plus ancienne à la plus récente. */
export const listAttachments = (db: Executor, ticketId: string): Promise<AttachmentRow[]> =>
  db
    .select()
    .from(ticketAttachment)
    .where(and(eq(ticketAttachment.ticketId, ticketId), isNull(ticketAttachment.removedAt)))
    .orderBy(asc(ticketAttachment.createdAt), asc(ticketAttachment.id));

/** Une pièce jointe encore sur son ticket. */
export const findAttachment = async (db: Executor, id: string): Promise<AttachmentRow | undefined> => {
  const [row] = await db
    .select()
    .from(ticketAttachment)
    .where(and(eq(ticketAttachment.id, id), isNull(ticketAttachment.removedAt)));
  return row;
};

/** Les clés de stockage de toutes les pièces jointes, retirées comprises : leurs fichiers sont à garder. */
export const listAttachmentStorageKeys = async (db: Executor): Promise<string[]> =>
  (await db.select({ storageKey: ticketAttachment.storageKey }).from(ticketAttachment)).map(
    (row) => row.storageKey,
  );
