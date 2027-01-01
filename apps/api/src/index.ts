import { serve } from '@hono/node-server';
import { createApp } from './app.ts';
import { loadConfig } from './config.ts';
import { createDatabase, runMigrations } from './data/database/client.ts';
import { purgeDeletedProjects } from './data/database/projects/projects.mutations.ts';
import { purgeLimit } from './features/projects/projects.dto.ts';
import { purgeAttachments } from './features/tickets/tickets.helpers.ts';
import { createGoogleAuth } from './lib/auth/google.ts';
import { createLogger } from './lib/logger.ts';

/** Dossier des migrations : apps/api/drizzle, que l'on tourne depuis src/ (dev) ou dist/ (build). */
const MIGRATIONS_FOLDER = new URL('../drizzle', import.meta.url).pathname;

const config = loadConfig();
const logger = createLogger(config);
const { db, close } = createDatabase(config.databaseUrl);

await runMigrations(db, MIGRATIONS_FOLDER);
logger.info('migrations appliquées');

/**
 * Ménage, au démarrage puis toutes les six heures : les projets supprimés depuis plus de 30 jours,
 * puis les pièces jointes retirées depuis plus d'un jour et les fichiers qui n'ont plus de ticket.
 */
const PURGE_EVERY_MS = 6 * 60 * 60 * 1000;
const purge = async () => {
  try {
    const count = await purgeDeletedProjects(db, purgeLimit(new Date()));
    if (count > 0) logger.info(`${String(count)} projet(s) supprimé(s) effacé(s) pour de bon`);
  } catch (error) {
    logger.error({ err: error }, 'effacement des projets supprimés impossible');
  }
  try {
    const count = await purgeAttachments(db, config.attachments, new Date());
    if (count > 0) logger.info(`${String(count)} fichier(s) joint(s) effacé(s) pour de bon`);
  } catch (error) {
    logger.error({ err: error }, 'ménage des pièces jointes impossible');
  }
};
await purge();
const purgeTimer = setInterval(() => void purge(), PURGE_EVERY_MS);

const app = createApp({ config, db, logger, google: createGoogleAuth(config.auth) });
const server = serve({ fetch: app.fetch, port: config.port }, (info) => {
  logger.info(`API démarrée sur http://localhost:${info.port}`);
  if (config.apiDocsEnabled) logger.info(`Documentation : http://localhost:${info.port}/docs`);
});

const shutdown = (signal: string) => {
  logger.info(`${signal} reçu, arrêt…`);
  clearInterval(purgeTimer);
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
