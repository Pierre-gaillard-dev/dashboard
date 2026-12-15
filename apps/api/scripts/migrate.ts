/**
 * Applique les migrations sur DATABASE_URL (sans démarrer l'API).
 * Usage : pnpm --filter @dashboard/api db:migrate
 */
import { createDatabase, runMigrations } from '../src/data/database/client.ts';

const url = process.env.DATABASE_URL;
if (!url) throw new Error('DATABASE_URL manquant');

const { db, close } = createDatabase(url);
await runMigrations(db, new URL('../drizzle', import.meta.url).pathname);
await close();
console.log('Migrations appliquées.');
