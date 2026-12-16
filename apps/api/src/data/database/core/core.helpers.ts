import { and, gt, isNull } from 'drizzle-orm';
import { session } from './core.tables.ts';

/** Session utilisable : ni révoquée, ni expirée. */
export const activeSession = (now: Date) => and(isNull(session.revokedAt), gt(session.expiresAt, now));
