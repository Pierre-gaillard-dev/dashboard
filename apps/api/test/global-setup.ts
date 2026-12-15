/**
 * Prépare une base de test dédiée (<base>_test) sur le PostgreSQL du compose de dev,
 * applique les migrations et transmet son URL aux tests (inject('databaseUrl')).
 */
import postgres from 'postgres';
import type { TestProject } from 'vitest/node';
import { createDatabase, runMigrations } from '../src/data/database/client.ts';

declare module 'vitest' {
  export interface ProvidedContext {
    databaseUrl: string;
  }
}

const DEFAULT_URL = 'postgres://dashboard:dashboard@localhost:5432/dashboard';

export default async function setup(project: TestProject) {
  try {
    process.loadEnvFile(new URL('../../../.env.dev', import.meta.url));
  } catch {
    // Pas de .env.dev : valeurs par défaut du compose de dev.
  }

  const baseUrl = new URL(process.env.TEST_DATABASE_URL ?? process.env.DATABASE_URL ?? DEFAULT_URL);
  const testUrl = new URL(baseUrl);
  if (!process.env.TEST_DATABASE_URL) testUrl.pathname = `${baseUrl.pathname.replace(/^\//, '')}_test`;
  const testDbName = testUrl.pathname.replace(/^\//, '');

  const admin = postgres(baseUrl.toString(), { max: 1, onnotice: () => undefined });
  try {
    const exists = await admin`SELECT 1 FROM pg_database WHERE datname = ${testDbName}`;
    if (exists.length === 0) await admin.unsafe(`CREATE DATABASE "${testDbName.replaceAll('"', '""')}"`);
  } catch (error) {
    throw new Error(
      'Impossible de préparer la base de test. PostgreSQL est-il lancé ? (docker compose -f compose.dev.yml up -d)',
      { cause: error },
    );
  } finally {
    await admin.end();
  }

  const { db, close } = createDatabase(testUrl.toString());
  await runMigrations(db, new URL('../drizzle', import.meta.url).pathname);
  await close();

  project.provide('databaseUrl', testUrl.toString());
}
