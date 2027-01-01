import type { language, session } from './core.tables.ts';

export type LanguageRow = typeof language.$inferSelect;

export type SessionRow = typeof session.$inferSelect;
export type SessionValues = Pick<
  SessionRow,
  'tokenHash' | 'platform' | 'deviceName' | 'accountName' | 'expiresAt'
>;
export type SessionTokenValues = Pick<SessionRow, 'tokenHash' | 'expiresAt'>;
