import { and, asc, eq, inArray, isNull, ne, type SQL } from 'drizzle-orm';
import { conflict, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { ticket, ticketLabel } from './tickets.tables.ts';
import type { TicketContainer, TicketRecord, TicketRow } from './tickets.types.ts';

/* ───────────── Erreurs ───────────── */

export const statusSlugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par un autre statut') : error;

export const labelSlugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé dans ce projet') : error;

/* ───────────── Labels d'un ticket ───────────── */

export const withLabels = async (db: Executor, rows: TicketRow[]): Promise<TicketRecord[]> => {
  if (rows.length === 0) return [];
  const links = await db
    .select()
    .from(ticketLabel)
    .where(
      inArray(
        ticketLabel.ticketId,
        rows.map((r) => r.id),
      ),
    );
  return rows.map((row) => ({
    ...row,
    labelIds: links.filter((l) => l.ticketId === row.id).map((l) => l.labelId),
  }));
};

/** Remplace l'ensemble des labels d'un ticket. */
export const replaceLabels = async (db: Executor, ticketId: string, labelIds: readonly string[]) => {
  await db.delete(ticketLabel).where(eq(ticketLabel.ticketId, ticketId));
  if (labelIds.length > 0) {
    await db.insert(ticketLabel).values([...new Set(labelIds)].map((labelId) => ({ ticketId, labelId })));
  }
};

/* ───────────── Positions ───────────── */

export const containerWhere = (c: TicketContainer): SQL | undefined =>
  c.parentId === null
    ? and(eq(ticket.projectId, c.projectId), isNull(ticket.parentId), eq(ticket.statusId, c.statusId))
    : eq(ticket.parentId, c.parentId);

export const sameContainer = (a: TicketContainer, b: TicketContainer) =>
  a.parentId === b.parentId && (a.parentId !== null || a.statusId === b.statusId);

/** Ids d'une liste, dans l'ordre ; `excludeId` retire un ticket de la liste. */
export const siblingIds = async (
  db: Executor,
  container: TicketContainer,
  excludeId?: string,
): Promise<string[]> => {
  const rows = await db
    .select({ id: ticket.id })
    .from(ticket)
    .where(
      excludeId === undefined
        ? containerWhere(container)
        : and(containerWhere(container), ne(ticket.id, excludeId)),
    )
    .orderBy(asc(ticket.position), asc(ticket.createdAt));
  return rows.map((r) => r.id);
};

/** Réécrit les positions 0..n-1 d'une liste, dans l'ordre donné. */
export const writePositions = async (db: Executor, orderedIds: readonly string[]) => {
  for (const [position, id] of orderedIds.entries()) {
    await db.update(ticket).set({ position }).where(eq(ticket.id, id));
  }
};

/** Resserre les positions de la liste qu'un ticket vient de quitter. */
export const renumber = async (db: Executor, removed: TicketRow) => {
  await writePositions(db, await siblingIds(db, removed, removed.id));
};
