import { and, eq } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { one } from '../helpers.ts';
import { activeSession } from './core.helpers.ts';
import { session } from './core.tables.ts';
import type { SessionRow, SessionTokenValues, SessionValues } from './core.types.ts';

/* ───────────── Sessions ───────────── */

export const createSession = async (db: Executor, values: SessionValues): Promise<SessionRow> =>
  one(await db.insert(session).values(values).returning());

/**
 * Rotation du refresh token : nouveau hash, nouvelle échéance.
 * Conditionnée à l'ancien hash : deux refresh concurrents avec le même token ne passent pas tous les deux.
 */
export const rotateSessionToken = async (
  db: Executor,
  id: string,
  previousHash: string,
  values: SessionTokenValues,
  now = new Date(),
): Promise<SessionRow | undefined> => {
  const [row] = await db
    .update(session)
    .set({ ...values, lastUsedAt: now })
    .where(and(eq(session.id, id), eq(session.tokenHash, previousHash), activeSession(now)))
    .returning();
  return row;
};

/** Renvoie false si la session n'existe pas ou n'est plus active. */
export const revokeSession = async (db: Executor, id: string, now = new Date()): Promise<boolean> => {
  const rows = await db
    .update(session)
    .set({ revokedAt: now })
    .where(and(eq(session.id, id), activeSession(now)))
    .returning({ id: session.id });
  return rows.length > 0;
};
