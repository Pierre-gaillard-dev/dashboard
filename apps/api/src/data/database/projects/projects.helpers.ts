import { asc, eq, inArray } from 'drizzle-orm';
import { conflict, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { projectStack, txProject } from './projects.tables.ts';
import type { ProjectRecord, ProjectRow } from './projects.types.ts';

/* ───────────── Erreurs ───────────── */

export const projectSlugTaken = (error: unknown) =>
  isUniqueViolation(error)
    ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par un autre projet dans cette langue')
    : error;

export const stackSlugTaken = (error: unknown) =>
  isUniqueViolation(error) ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par une autre stack') : error;

/* ───────────── Relations ───────────── */

/** Charge traductions et stacks de plusieurs projets en deux requêtes. */
export const withRelations = async (db: Executor, rows: ProjectRow[]): Promise<ProjectRecord[]> => {
  if (rows.length === 0) return [];
  const ids = rows.map((r) => r.id);
  const [translations, stacks] = await Promise.all([
    db.select().from(txProject).where(inArray(txProject.projectId, ids)).orderBy(asc(txProject.languageCode)),
    db.select().from(projectStack).where(inArray(projectStack.projectId, ids)),
  ]);
  return rows.map((row) => ({
    ...row,
    translations: translations.filter((t) => t.projectId === row.id),
    stackIds: stacks.filter((s) => s.projectId === row.id).map((s) => s.stackId),
  }));
};

/** Remplace l'ensemble des stacks d'un projet. */
export const replaceStacks = async (db: Executor, projectId: string, stackIds: readonly string[]) => {
  await db.delete(projectStack).where(eq(projectStack.projectId, projectId));
  if (stackIds.length > 0) {
    await db.insert(projectStack).values([...new Set(stackIds)].map((stackId) => ({ projectId, stackId })));
  }
};
