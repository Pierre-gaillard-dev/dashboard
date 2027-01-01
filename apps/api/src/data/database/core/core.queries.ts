import { and, asc, desc, eq } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { activeSession } from './core.helpers.ts';
import { language, session } from './core.tables.ts';
import type { LanguageRow, SessionRow } from './core.types.ts';

/* ───────────── Langues ───────────── */

export const listLanguages = (db: Executor): Promise<LanguageRow[]> =>
  db.select().from(language).orderBy(asc(language.code));

export const languageExists = async (db: Executor, code: string): Promise<boolean> => {
  const rows = await db
    .select({ code: language.code })
    .from(language)
    .where(eq(language.code, code))
    .limit(1);
  return rows.length > 0;
};

/* ───────────── Sessions ───────────── */

export const findActiveSessionByTokenHash = async (
  db: Executor,
  tokenHash: string,
  now = new Date(),
): Promise<SessionRow | undefined> => {
  const [row] = await db
    .select()
    .from(session)
    .where(and(eq(session.tokenHash, tokenHash), activeSession(now)));
  return row;
};

export const isSessionActive = async (db: Executor, id: string, now = new Date()): Promise<boolean> => {
  const rows = await db
    .select({ id: session.id })
    .from(session)
    .where(and(eq(session.id, id), activeSession(now)))
    .limit(1);
  return rows.length > 0;
};

/** Le nom du compte gardé par une session, s'il a été lu à sa connexion. */
export const findSessionAccountName = async (db: Executor, id: string): Promise<string | null> => {
  const [row] = await db.select({ accountName: session.accountName }).from(session).where(eq(session.id, id));
  return row?.accountName ?? null;
};

export const listActiveSessions = (db: Executor, now = new Date()): Promise<SessionRow[]> =>
  db
    .select()
    .from(session)
    .where(activeSession(now))
    .orderBy(desc(session.lastUsedAt), desc(session.createdAt));
