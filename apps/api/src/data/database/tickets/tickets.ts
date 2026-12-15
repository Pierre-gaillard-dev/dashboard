import { and, asc, eq, inArray, isNull, max, ne, sql, type SQL } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { ticket, ticketLabel } from '../schema/index.ts';
import { definedOnly, one, type Patch } from '../utils.ts';

export type TicketRow = typeof ticket.$inferSelect;
export type TicketValues = Omit<typeof ticket.$inferInsert, 'id' | 'createdAt' | 'updatedAt' | 'position'>;

export interface TicketRecord extends TicketRow {
  labelIds: string[];
}

/**
 * Liste ordonnée dans laquelle se trouve un ticket :
 * - sous-ticket : les enfants de son parent ;
 * - premier niveau : la colonne (projet + statut).
 */
interface Container {
  projectId: string;
  parentId: string | null;
  statusId: string;
}

const containerWhere = (c: Container): SQL | undefined =>
  c.parentId === null
    ? and(eq(ticket.projectId, c.projectId), isNull(ticket.parentId), eq(ticket.statusId, c.statusId))
    : eq(ticket.parentId, c.parentId);

const sameContainer = (a: Container, b: Container) =>
  a.parentId === b.parentId && (a.parentId !== null || a.statusId === b.statusId);

const withLabels = async (db: Executor, rows: TicketRow[]): Promise<TicketRecord[]> => {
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

const replaceLabels = async (db: Executor, ticketId: string, labelIds: readonly string[]) => {
  await db.delete(ticketLabel).where(eq(ticketLabel.ticketId, ticketId));
  if (labelIds.length > 0) {
    await db.insert(ticketLabel).values([...new Set(labelIds)].map((labelId) => ({ ticketId, labelId })));
  }
};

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

/** Crée le ticket en fin de liste (colonne ou enfants du parent). */
export const createTicket = async (
  db: Executor,
  values: TicketValues,
  labelIds: readonly string[],
): Promise<TicketRecord> => {
  const id = await db.transaction(async (tx) => {
    const container = {
      projectId: values.projectId,
      parentId: values.parentId ?? null,
      statusId: values.statusId,
    };
    const [last] = await tx
      .select({ value: max(ticket.position) })
      .from(ticket)
      .where(containerWhere(container));
    const position = (last?.value ?? -1) + 1;
    const created = one(
      await tx
        .insert(ticket)
        .values({ ...values, position })
        .returning({ id: ticket.id }),
    );
    await replaceLabels(tx, created.id, labelIds);
    return created.id;
  });
  const record = await findTicket(db, id);
  if (!record) throw new Error('Ticket créé introuvable');
  return record;
};

/** Renvoie undefined si le ticket n'existe pas. labelIds absent = labels inchangés. */
export const updateTicket = async (
  db: Executor,
  id: string,
  patch: Patch<Pick<TicketValues, 'name' | 'body' | 'priority' | 'isArchived'>>,
  labelIds?: readonly string[],
): Promise<TicketRecord | undefined> => {
  const updated = await db.transaction(async (tx) => {
    const rows = await tx
      .update(ticket)
      .set({ ...definedOnly(patch), updatedAt: new Date() })
      .where(eq(ticket.id, id))
      .returning({ id: ticket.id });
    if (rows.length === 0) return false;
    if (labelIds) await replaceLabels(tx, id, labelIds);
    return true;
  });
  return updated ? findTicket(db, id) : undefined;
};

/** Supprime le ticket et ses descendants (cascade), puis resserre les positions de sa liste. */
export const deleteTicket = async (db: Executor, id: string): Promise<boolean> =>
  db.transaction(async (tx) => {
    const [deleted] = await tx.delete(ticket).where(eq(ticket.id, id)).returning();
    if (!deleted) return false;
    await renumber(tx, deleted);
    return true;
  });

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

/** Réécrit les positions 0..n-1 d'une liste, dans l'ordre donné. */
const writePositions = async (db: Executor, orderedIds: readonly string[]) => {
  for (const [position, id] of orderedIds.entries()) {
    await db.update(ticket).set({ position }).where(eq(ticket.id, id));
  }
};

/** Ids d'une liste, dans l'ordre ; `excludeId` retire un ticket de la liste. */
const siblingIds = async (db: Executor, container: Container, excludeId?: string): Promise<string[]> => {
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

const renumber = async (db: Executor, removed: TicketRow) => {
  await writePositions(db, await siblingIds(db, removed, removed.id));
};

export interface TicketMoveInput {
  statusId: string;
  parentId: string | null;
  /** Index visé dans la liste de destination ; absent = place actuelle, ou fin de liste si on change de liste. */
  position?: number | undefined;
  startDate: Date | null;
  endDate: Date | null;
}

/** Déplace un ticket (statut, parent, position) et renumérote les listes concernées, en une transaction. */
export const moveTicket = async (
  db: Executor,
  current: TicketRow,
  input: TicketMoveInput,
): Promise<TicketRecord | undefined> => {
  await db.transaction(async (tx) => {
    const target: Container = {
      projectId: current.projectId,
      parentId: input.parentId,
      statusId: input.statusId,
    };
    const stays = sameContainer(current, target);
    const siblings = await siblingIds(tx, target, current.id);

    const currentIndex = stays ? (await siblingIds(tx, current)).indexOf(current.id) : siblings.length;
    const index = Math.min(Math.max(input.position ?? currentIndex, 0), siblings.length);
    siblings.splice(index, 0, current.id);

    await tx
      .update(ticket)
      .set({
        statusId: input.statusId,
        parentId: input.parentId,
        startDate: input.startDate,
        endDate: input.endDate,
        updatedAt: new Date(),
      })
      .where(eq(ticket.id, current.id));
    await writePositions(tx, siblings);
    if (!stays) await renumber(tx, current);
  });
  return findTicket(db, current.id);
};
