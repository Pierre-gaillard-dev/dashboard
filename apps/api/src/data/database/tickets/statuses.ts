import { and, asc, eq, max } from 'drizzle-orm';
import { conflict, isForeignKeyViolation, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { status } from '../schema/index.ts';
import { definedOnly, one, type Patch } from '../utils.ts';

export type StatusRow = typeof status.$inferSelect;
export type StatusValues = Omit<typeof status.$inferInsert, 'id'>;

const slugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par un autre statut') : error;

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
    .where(and(eq(status.category, category)))
    .orderBy(asc(status.position))
    .limit(1);
  return row;
};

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
    throw slugTaken(error);
  }
};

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
    throw slugTaken(error);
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
