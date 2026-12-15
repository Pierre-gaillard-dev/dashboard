import { asc, eq, inArray } from 'drizzle-orm';
import { conflict, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { definedOnly, one, type Patch } from '../utils.ts';
import { stack } from '../schema/index.ts';

export type StackRow = typeof stack.$inferSelect;
export type StackInsert = Omit<typeof stack.$inferInsert, 'id'>;

const slugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par une autre stack') : error;

export const listStacks = (db: Executor): Promise<StackRow[]> =>
  db.select().from(stack).orderBy(asc(stack.title));

export const createStack = async (db: Executor, values: StackInsert): Promise<StackRow> => {
  try {
    return one(await db.insert(stack).values(values).returning());
  } catch (error) {
    throw slugTaken(error);
  }
};

export const updateStack = async (
  db: Executor,
  id: string,
  patch: Patch<StackInsert>,
): Promise<StackRow | undefined> => {
  const values = definedOnly(patch);
  try {
    if (Object.keys(values).length === 0) {
      const [row] = await db.select().from(stack).where(eq(stack.id, id));
      return row;
    }
    const [row] = await db.update(stack).set(values).where(eq(stack.id, id)).returning();
    return row;
  } catch (error) {
    throw slugTaken(error);
  }
};

/** Renvoie false si la stack n'existe pas. */
export const deleteStack = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.delete(stack).where(eq(stack.id, id)).returning({ id: stack.id });
  return rows.length > 0;
};

/** Parmi les ids donnés, ceux qui n'existent pas. */
export const findMissingStackIds = async (db: Executor, ids: readonly string[]): Promise<string[]> => {
  if (ids.length === 0) return [];
  const rows = await db
    .select({ id: stack.id })
    .from(stack)
    .where(inArray(stack.id, [...ids]));
  const found = new Set(rows.map((r) => r.id));
  return ids.filter((id) => !found.has(id));
};
