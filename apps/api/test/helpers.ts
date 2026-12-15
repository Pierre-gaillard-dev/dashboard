import { sql } from 'drizzle-orm';
import { afterAll, beforeEach, inject } from 'vitest';
import { createApp } from '../src/app.ts';
import type { Config } from '../src/config.ts';
import { createDatabase } from '../src/data/database/client.ts';
import { createLogger } from '../src/lib/logger.ts';

/**
 * App branchée sur la base de test. Les données sont remises à zéro avant chaque test :
 * tables vidées, langues et statuts par défaut conservés / recréés.
 */
export const setupTestApp = () => {
  const config: Config = {
    env: 'test',
    port: 0,
    logLevel: 'silent',
    databaseUrl: inject('databaseUrl'),
    defaultLanguage: 'fr',
    apiDocsEnabled: true,
  };
  const { db, close } = createDatabase(config.databaseUrl);
  const app = createApp({ config, db, logger: createLogger(config) });

  beforeEach(async () => {
    await db.execute(sql`
      TRUNCATE ticket_label, ticket_attachment, ticket, label, status,
               project_stack, tx_project_bloc, project_bloc, tx_project, project, stack,
               diagram, session
      RESTART IDENTITY CASCADE
    `);
    await db.execute(sql`
      INSERT INTO status (slug, name, category, position, color) VALUES
        ('todo', 'À faire', 'todo', 0, '#94a3b8'),
        ('in-progress', 'En cours', 'in_progress', 1, '#3b82f6'),
        ('done', 'Terminé', 'done', 2, '#22c55e')
    `);
  });

  afterAll(async () => {
    await close();
  });

  /** Requête JSON sur l'app ; renvoie le statut et le corps décodé. */
  const request = async <T = unknown>(method: string, path: string, body?: unknown) => {
    const res = await app.request(path, {
      method,
      ...(body === undefined
        ? {}
        : { body: JSON.stringify(body), headers: { 'content-type': 'application/json' } }),
    });
    const text = await res.text();
    return { status: res.status, body: (text ? JSON.parse(text) : null) as T };
  };

  return { app, db, request };
};
