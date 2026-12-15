import { and, desc, eq, gt, isNull } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { session } from '../schema/index.ts';
import { one } from '../utils.ts';

export type SessionRow = typeof session.$inferSelect;

/** Session utilisable : ni révoquée, ni expirée. */
const active = (now: Date) => and(isNull(session.revokedAt), gt(session.expiresAt, now));

export const createSession = async (
  db: Executor,
  values: Pick<SessionRow, 'tokenHash' | 'platform' | 'deviceName' | 'expiresAt'>,
): Promise<SessionRow> => one(await db.insert(session).values(values).returning());

export const findActiveSessionByTokenHash = async (
  db: Executor,
  tokenHash: string,
  now = new Date(),
): Promise<SessionRow | undefined> => {
  const [row] = await db
    .select()
    .from(session)
    .where(and(eq(session.tokenHash, tokenHash), active(now)));
  return row;
};

export const isSessionActive = async (db: Executor, id: string, now = new Date()): Promise<boolean> => {
  const rows = await db
    .select({ id: session.id })
    .from(session)
    .where(and(eq(session.id, id), active(now)))
    .limit(1);
  return rows.length > 0;
};

/**
 * Rotation du refresh token : nouveau hash, nouvelle échéance.
 * Conditionnée à l'ancien hash : deux refresh concurrents avec le même token ne passent pas tous les deux.
 */
export const rotateSessionToken = async (
  db: Executor,
  id: string,
  previousHash: string,
  values: Pick<SessionRow, 'tokenHash' | 'expiresAt'>,
  now = new Date(),
): Promise<SessionRow | undefined> => {
  const [row] = await db
    .update(session)
    .set({ ...values, lastUsedAt: now })
    .where(and(eq(session.id, id), eq(session.tokenHash, previousHash), active(now)))
    .returning();
  return row;
};

export const listActiveSessions = (db: Executor, now = new Date()): Promise<SessionRow[]> =>
  db.select().from(session).where(active(now)).orderBy(desc(session.lastUsedAt), desc(session.createdAt));

/** Renvoie false si la session n'existe pas ou n'est plus active. */
export const revokeSession = async (db: Executor, id: string, now = new Date()): Promise<boolean> => {
  const rows = await db
    .update(session)
    .set({ revokedAt: now })
    .where(and(eq(session.id, id), active(now)))
    .returning({ id: session.id });
  return rows.length > 0;
};
