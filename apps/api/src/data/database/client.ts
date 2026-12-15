import { drizzle } from 'drizzle-orm/postgres-js';
import { migrate } from 'drizzle-orm/postgres-js/migrator';
import postgres from 'postgres';
import * as schema from './schema/index.ts';

export const createDatabase = (url: string) => {
  const client = postgres(url, { max: 10, onnotice: () => undefined });
  const db = drizzle({ client, schema, casing: 'snake_case' });
  return { db, close: () => client.end({ timeout: 5 }) };
};

export type Database = ReturnType<typeof createDatabase>['db'];
export type Transaction = Parameters<Parameters<Database['transaction']>[0]>[0];
/** Une fonction d'accès accepte la base ou une transaction en cours. */
export type Executor = Database | Transaction;

export const runMigrations = (db: Database, migrationsFolder: string) => migrate(db, { migrationsFolder });
