/**
 * Génère docs/database/schema.dbml depuis le schéma Drizzle (source de vérité).
 * Usage : pnpm --filter @dashboard/api db:dbml
 *
 * Post-traitements :
 * - noms de colonnes convertis en snake_case (le schéma utilise `casing: 'snake_case'`,
 *   que le générateur ne connaît pas) ;
 * - un TableGroup par domaine, d'après son fichier `<domaine>/<domaine>.tables.ts`.
 */
import { writeFile } from 'node:fs/promises';
import { getTableName, is } from 'drizzle-orm';
import { PgTable } from 'drizzle-orm/pg-core';
import { pgGenerate } from 'drizzle-dbml-generator';
import * as core from '../src/data/database/core/core.tables.ts';
import * as diagrams from '../src/data/database/diagrams/diagrams.tables.ts';
import * as projects from '../src/data/database/projects/projects.tables.ts';
import * as schema from '../src/data/database/schema.ts';
import * as tickets from '../src/data/database/tickets/tickets.tables.ts';

const out = new URL('../../../docs/database/schema.dbml', import.meta.url).pathname;

const toSnakeCase = (dbml: string) =>
  dbml.replace(/\b[a-z][a-z0-9]*(?:[A-Z][a-z0-9]*)+\b/g, (word) =>
    word.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`),
  );

const tableGroup = (name: string, module: Record<string, unknown>) => {
  const tables = Object.values(module)
    .filter((value): value is PgTable => is(value, PgTable))
    .map((table) => `  ${getTableName(table)}`);
  return `TableGroup ${name} {\n${tables.join('\n')}\n}`;
};

const header = [
  '// FICHIER GÉNÉRÉ depuis le schéma Drizzle (apps/api/src/data/database/*/*.tables.ts) : ne pas modifier à la main.',
  '// Régénérer : pnpm --filter @dashboard/api db:dbml — Explications métier : docs/database/',
].join('\n');

const groups = [
  tableGroup('core', core),
  tableGroup('projects', projects),
  tableGroup('tickets', tickets),
  tableGroup('diagrams', diagrams),
].join('\n\n');

const dbml = toSnakeCase(pgGenerate({ schema, relational: false }));
await writeFile(out, `${header}\n\n${groups}\n\n${dbml.trim()}\n`);
console.log(`DBML généré : ${out}`);
