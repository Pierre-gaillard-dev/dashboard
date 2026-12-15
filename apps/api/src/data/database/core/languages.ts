import { asc, eq } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { language } from '../schema/index.ts';

export type LanguageRow = typeof language.$inferSelect;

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
