import { and, asc, eq, inArray } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import { withRelations } from './projects.helpers.ts';
import { project, stack, txProject } from './projects.tables.ts';
import type { ProjectRecord, StackRow } from './projects.types.ts';

/* ───────────── Projets ───────────── */

export const listProjects = async (db: Executor): Promise<ProjectRecord[]> =>
  withRelations(db, await db.select().from(project).orderBy(asc(project.position), asc(project.createdAt)));

export const findProject = async (db: Executor, id: string): Promise<ProjectRecord | undefined> => {
  const rows = await db.select().from(project).where(eq(project.id, id));
  const [record] = await withRelations(db, rows);
  return record;
};

export const projectExists = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.select({ id: project.id }).from(project).where(eq(project.id, id)).limit(1);
  return rows.length > 0;
};

/** Slugs déjà pris dans une langue (pour générer un slug libre à la création). */
export const findTakenSlugs = async (
  db: Executor,
  languageCode: string,
  candidates: readonly string[],
): Promise<Set<string>> => {
  if (candidates.length === 0) return new Set();
  const rows = await db
    .select({ slug: txProject.slug })
    .from(txProject)
    .where(and(eq(txProject.languageCode, languageCode), inArray(txProject.slug, [...candidates])));
  return new Set(rows.map((r) => r.slug));
};

/* ───────────── Stacks ───────────── */

export const listStacks = (db: Executor): Promise<StackRow[]> =>
  db.select().from(stack).orderBy(asc(stack.title));

export const findStack = async (db: Executor, id: string): Promise<StackRow | undefined> => {
  const [row] = await db.select().from(stack).where(eq(stack.id, id));
  return row;
};

/** Parmi les ids donnés, ceux qui n'existent pas. */
export const findMissingStackIds = async (db: Executor, ids: readonly string[]): Promise<string[]> => {
  if (ids.length === 0) return [];
  const rows = await db
    .select({ id: stack.id })
    .from(stack)
    .where(inArray(stack.id, [...ids]));
  const found = new Set(rows.map((r) => r.id));
  return ids.filter((id) => !found.has(id));
};
