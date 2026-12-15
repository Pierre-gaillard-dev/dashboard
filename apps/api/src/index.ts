import { serve } from '@hono/node-server';
import { createApp } from './app.ts';
import { loadConfig } from './config.ts';
import { createDatabase, runMigrations } from './data/database/client.ts';
import { createGoogleAuth } from './lib/auth/google.ts';
import { createLogger } from './lib/logger.ts';

/** Dossier des migrations : apps/api/drizzle, que l'on tourne depuis src/ (dev) ou dist/ (build). */
const MIGRATIONS_FOLDER = new URL('../drizzle', import.meta.url).pathname;

const config = loadConfig();
const logger = createLogger(config);
const { db, close } = createDatabase(config.databaseUrl);

await runMigrations(db, MIGRATIONS_FOLDER);
logger.info('migrations appliquées');

const app = createApp({ config, db, logger, google: createGoogleAuth(config.auth) });
const server = serve({ fetch: app.fetch, port: config.port }, (info) => {
  logger.info(`API démarrée sur http://localhost:${info.port}`);
  if (config.apiDocsEnabled) logger.info(`Documentation : http://localhost:${info.port}/docs`);
});

const shutdown = (signal: string) => {
  logger.info(`${signal} reçu, arrêt…`);
  server.close(() => {
    void close().then(() => process.exit(0));
  });
};
process.on('SIGINT', () => {
  shutdown('SIGINT');
});
process.on('SIGTERM', () => {
  shutdown('SIGTERM');
});
