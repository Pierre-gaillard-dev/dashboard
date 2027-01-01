import { and, eq, gt, isNotNull, isNull, lt, max } from 'drizzle-orm';
import { conflict, isForeignKeyViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { definedOnly, one, type Patch } from '../helpers.ts';
import {
  containerWhere,
  labelSlugTaken,
  renumber,
  replaceLabels,
  sameContainer,
  siblingIds,
  statusSlugTaken,
  writePositions,
} from './tickets.helpers.ts';
import { findLabel, findStatus, findTicket } from './tickets.queries.ts';
import { label, status, ticket, ticketAttachment } from './tickets.tables.ts';
import type {
  AttachmentRow,
  AttachmentValues,
  LabelRow,
  LabelValues,
  StatusRow,
  StatusValues,
  TicketContainer,
  TicketMoveInput,
  TicketRecord,
  TicketRow,
  TicketValues,
} from './tickets.types.ts';

/* ───────────── Statuts ───────────── */

/** Sans position : ajouté en dernière colonne. */
export const createStatus = async (
  db: Executor,
  values: Omit<StatusValues, 'position'> & { position?: number | undefined },
): Promise<StatusRow> => {
  try {
    let position = values.position;
    if (position === undefined) {
      const [last] = await db.select({ value: max(status.position) }).from(status);
      position = (last?.value ?? -1) + 1;
    }
    return one(
      await db
        .insert(status)
        .values({ ...values, position })
        .returning(),
    );
  } catch (error) {
    throw statusSlugTaken(error);
  }
};

/** Renvoie undefined si le statut n'existe pas. */
export const updateStatus = async (
  db: Executor,
  id: string,
  patch: Patch<StatusValues>,
): Promise<StatusRow | undefined> => {
  const values = definedOnly(patch);
  if (Object.keys(values).length === 0) return findStatus(db, id);
  try {
    const [row] = await db.update(status).set(values).where(eq(status.id, id)).returning();
    return row;
  } catch (error) {
    throw statusSlugTaken(error);
  }
};

/** Renvoie false si le statut n'existe pas. Refusé si des tickets l'utilisent. */
export const deleteStatus = async (db: Executor, id: string): Promise<boolean> => {
  try {
    const rows = await db.delete(status).where(eq(status.id, id)).returning({ id: status.id });
    return rows.length > 0;
  } catch (error) {
    if (isForeignKeyViolation(error)) {
      throw conflict('STATUS_IN_USE', 'Des tickets utilisent encore ce statut');
    }
    throw error;
  }
};

/* ───────────── Labels ───────────── */

export const createLabel = async (
  db: Executor,
  projectId: string,
  values: LabelValues,
): Promise<LabelRow> => {
  try {
    return one(
      await db
        .insert(label)
        .values({ ...values, projectId })
        .returning(),
    );
  } catch (error) {
    throw labelSlugTaken(error);
  }
};

/** Renvoie undefined si le label n'existe pas. */
export const updateLabel = async (
  db: Executor,
  id: string,
  patch: Patch<LabelValues>,
): Promise<LabelRow | undefined> => {
  const values = definedOnly(patch);
  if (Object.keys(values).length === 0) return findLabel(db, id);
  try {
    const [row] = await db.update(label).set(values).where(eq(label.id, id)).returning();
    return row;
  } catch (error) {
    throw labelSlugTaken(error);
  }
};

/** Renvoie false si le label n'existe pas. Le label est retiré des tickets (cascade). */
export const deleteLabel = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.delete(label).where(eq(label.id, id)).returning({ id: label.id });
  return rows.length > 0;
};

/* ───────────── Tickets ───────────── */

/** Crée le ticket en fin de liste (colonne ou enfants du parent). */
export const createTicket = async (
  db: Executor,
  values: TicketValues,
  labelIds: readonly string[],
): Promise<TicketRecord> => {
  const id = await db.transaction(async (tx) => {
    const container: TicketContainer = {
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

/** Déplace un ticket (statut, parent, position) et renumérote les listes concernées, en une transaction. */
export const moveTicket = async (
  db: Executor,
  current: TicketRow,
  input: TicketMoveInput,
): Promise<TicketRecord | undefined> => {
  await db.transaction(async (tx) => {
    const target: TicketContainer = {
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

/* ───────────── Pièces jointes ───────────── */

export const createAttachment = async (db: Executor, values: AttachmentValues): Promise<AttachmentRow> =>
  one(await db.insert(ticketAttachment).values(values).returning());

/** Retire une pièce jointe de son ticket, sans l'effacer. Renvoie false si elle n'y est pas. */
export const removeAttachment = async (db: Executor, id: string, now = new Date()): Promise<boolean> => {
  const rows = await db
    .update(ticketAttachment)
    .set({ removedAt: now })
    .where(and(eq(ticketAttachment.id, id), isNull(ticketAttachment.removedAt)))
    .returning({ id: ticketAttachment.id });
  return rows.length > 0;
};

/** Remet une pièce jointe retirée après `after`. Renvoie undefined si elle n'est pas retirée, ou trop tôt. */
export const restoreAttachment = async (
  db: Executor,
  id: string,
  after: Date,
): Promise<AttachmentRow | undefined> => {
  const [row] = await db
    .update(ticketAttachment)
    .set({ removedAt: null })
    .where(
      and(
        eq(ticketAttachment.id, id),
        isNotNull(ticketAttachment.removedAt),
        gt(ticketAttachment.removedAt, after),
      ),
    )
    .returning();
  return row;
};

/** Efface les pièces jointes retirées avant `before`. Renvoie les clés de stockage de leurs fichiers. */
export const purgeRemovedAttachments = async (db: Executor, before: Date): Promise<string[]> =>
  (
    await db
      .delete(ticketAttachment)
      .where(and(isNotNull(ticketAttachment.removedAt), lt(ticketAttachment.removedAt, before)))
      .returning({ storageKey: ticketAttachment.storageKey })
  ).map((row) => row.storageKey);
