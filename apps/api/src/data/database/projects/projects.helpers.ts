import { and, asc, eq, inArray, isNotNull, isNull } from 'drizzle-orm';
import { conflict, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { project, projectBloc, projectStack, stack, txProject, txProjectBloc } from './projects.tables.ts';
import type {
  CompleteProjectTranslationRow,
  ProjectBlocRecord,
  ProjectBlocRow,
  ProjectRecord,
  ProjectRow,
  ProjectTranslationRow,
  StackRow,
} from './projects.types.ts';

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

/* ───────────── Publication ───────────── */

/** Condition SQL d'une traduction publiable (meta remplies). */
export const completeTranslation = and(isNotNull(txProject.metaTitle), isNotNull(txProject.metaDescription));

export const isCompleteTranslation = (t: ProjectTranslationRow): t is CompleteProjectTranslationRow =>
  t.metaTitle !== null && t.metaDescription !== null;

/** Stacks de plusieurs projets, triées par titre. */
export const stacksByProject = async (
  db: Executor,
  projectIds: readonly string[],
): Promise<Map<string, StackRow[]>> => {
  const byProject = new Map<string, StackRow[]>();
  if (projectIds.length === 0) return byProject;
  const rows = await db
    .select({ projectId: projectStack.projectId, stack })
    .from(projectStack)
    .innerJoin(stack, eq(stack.id, projectStack.stackId))
    .where(inArray(projectStack.projectId, [...projectIds]))
    .orderBy(asc(stack.title));
  for (const row of rows) byProject.set(row.projectId, [...(byProject.get(row.projectId) ?? []), row.stack]);
  return byProject;
};

/* ───────────── Blocs ───────────── */

/** Charge les traductions de plusieurs blocs en une requête. */
export const withBlocTranslations = async (
  db: Executor,
  rows: ProjectBlocRow[],
): Promise<ProjectBlocRecord[]> => {
  if (rows.length === 0) return [];
  const translations = await db
    .select()
    .from(txProjectBloc)
    .where(
      inArray(
        txProjectBloc.projectBlocId,
        rows.map((r) => r.id),
      ),
    )
    .orderBy(asc(txProjectBloc.languageCode));
  return rows.map((row) => ({
    ...row,
    translations: translations.filter((t) => t.projectBlocId === row.id),
  }));
};

/** Ids des blocs d'un projet, dans l'ordre. */
export const blocIds = async (db: Executor, projectId: string): Promise<string[]> => {
  const rows = await db
    .select({ id: projectBloc.id })
    .from(projectBloc)
    .where(eq(projectBloc.projectId, projectId))
    .orderBy(asc(projectBloc.position));
  return rows.map((r) => r.id);
};

/**
 * Réécrit les positions 0..n-1 des blocs d'un projet, dans l'ordre donné.
 * `position` est unique par projet : on passe d'abord par des positions négatives pour éviter les collisions.
 */
export const writeBlocPositions = async (db: Executor, orderedIds: readonly string[]) => {
  for (const [index, id] of orderedIds.entries()) {
    await db
      .update(projectBloc)
      .set({ position: -(index + 1) })
      .where(eq(projectBloc.id, id));
  }
  for (const [position, id] of orderedIds.entries()) {
    await db.update(projectBloc).set({ position }).where(eq(projectBloc.id, id));
  }
};

/* ───────────── Ordre et dates ───────────── */

/** Place `id` à l'index voulu (borné) dans une liste qui ne le contient pas. */
export const insertAt = (ids: readonly string[], id: string, index: number): string[] => {
  const list = [...ids];
  list.splice(Math.min(Math.max(index, 0), list.length), 0, id);
  return list;
};

/** Ids des projets, dans l'ordre d'affichage. Les projets supprimés n'ont pas de place. */
export const projectIds = async (db: Executor): Promise<string[]> => {
  const rows = await db
    .select({ id: project.id })
    .from(project)
    .where(isNull(project.deletedAt))
    .orderBy(asc(project.position), asc(project.createdAt));
  return rows.map((r) => r.id);
};

/** Le contenu d'un projet a changé (traductions, blocs) : met à jour son `updatedAt`. */
export const touchProject = async (db: Executor, projectId: string) => {
  await db.update(project).set({ updatedAt: new Date() }).where(eq(project.id, projectId));
};
