import { and, asc, eq, inArray } from 'drizzle-orm';
import { conflict, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { label } from '../schema/index.ts';
import { definedOnly, one, type Patch } from '../utils.ts';

export type LabelRow = typeof label.$inferSelect;
export type LabelValues = Omit<typeof label.$inferInsert, 'id' | 'projectId'>;

const slugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé dans ce projet') : error;

export const listLabels = (db: Executor, projectId: string): Promise<LabelRow[]> =>
  db.select().from(label).where(eq(label.projectId, projectId)).orderBy(asc(label.name));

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
    throw slugTaken(error);
  }
};

export const updateLabel = async (
  db: Executor,
  id: string,
  patch: Patch<LabelValues>,
): Promise<LabelRow | undefined> => {
  const values = definedOnly(patch);
  try {
    if (Object.keys(values).length === 0) {
      const [row] = await db.select().from(label).where(eq(label.id, id));
      return row;
    }
    const [row] = await db.update(label).set(values).where(eq(label.id, id)).returning();
    return row;
  } catch (error) {
    throw slugTaken(error);
  }
};

/** Renvoie false si le label n'existe pas. Le label est retiré des tickets (cascade). */
export const deleteLabel = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.delete(label).where(eq(label.id, id)).returning({ id: label.id });
  return rows.length > 0;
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
