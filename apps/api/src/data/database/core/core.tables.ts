import { pgEnum, pgTable, timestamp, uuid, varchar } from 'drizzle-orm/pg-core';
import { SESSION_PLATFORMS } from '@dashboard/shared';

/* TableGroup core */

/** Langue par défaut : configurée côté API (DEFAULT_LANGUAGE), pas en base. */
export const language = pgTable('language', {
  code: varchar({ length: 10 }).primaryKey(),
  name: varchar({ length: 100 }).notNull().unique(),
});

export const sessionPlatform = pgEnum('session_platform', SESSION_PLATFORMS);

/** Une ligne par appareil connecté. Mono-utilisateur : pas de user_id pour l'instant. */
export const session = pgTable('session', {
  id: uuid().primaryKey().defaultRandom(),
  tokenHash: varchar({ length: 255 }).notNull().unique(),
  platform: sessionPlatform().notNull(),
  deviceName: varchar({ length: 255 }),
  /** Le nom du compte Google, tel qu'il était à la connexion de cet appareil. */
  accountName: varchar({ length: 255 }),
  createdAt: timestamp({ withTimezone: true }).notNull().defaultNow(),
  lastUsedAt: timestamp({ withTimezone: true }),
  expiresAt: timestamp({ withTimezone: true }).notNull(),
  revokedAt: timestamp({ withTimezone: true }),
});
