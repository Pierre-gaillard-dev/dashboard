import { and, asc, eq, inArray, max } from 'drizzle-orm';
import { conflict, isForeignKeyViolation, isUniqueViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { project, projectStack, txProject } from '../schema/index.ts';
import { definedOnly, one, type Patch } from '../utils.ts';

export type ProjectRow = typeof project.$inferSelect;
export type ProjectTranslationRow = typeof txProject.$inferSelect;
export type ProjectValues = Omit<typeof project.$inferInsert, 'id' | 'createdAt' | 'updatedAt' | 'position'>;
export type ProjectTranslationValues = Omit<typeof txProject.$inferInsert, 'projectId'>;

export interface ProjectRecord extends ProjectRow {
  translations: ProjectTranslationRow[];
  stackIds: string[];
}

const slugTaken = (error: unknown) =>
  isUniqueViolation(error)
    ? conflict('SLUG_TAKEN', 'Ce slug est déjà utilisé par un autre projet dans cette langue')
    : error;

/** Charge traductions et stacks de plusieurs projets en deux requêtes. */
const withRelations = async (db: Executor, rows: ProjectRow[]): Promise<ProjectRecord[]> => {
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

const replaceStacks = async (db: Executor, projectId: string, stackIds: readonly string[]) => {
  await db.delete(projectStack).where(eq(projectStack.projectId, projectId));
  if (stackIds.length > 0) {
    await db.insert(projectStack).values([...new Set(stackIds)].map((stackId) => ({ projectId, stackId })));
  }
};

/** Crée le projet en dernière position, avec ses traductions et ses stacks. */
export const createProject = async (
  db: Executor,
  input: {
    values: ProjectValues;
    translations: ProjectTranslationValues[];
    stackIds: readonly string[];
  },
): Promise<ProjectRecord> => {
  try {
    const id = await db.transaction(async (tx) => {
      const [last] = await tx.select({ value: max(project.position) }).from(project);
      const position = (last?.value ?? -1) + 1;
      const created = one(
        await tx
          .insert(project)
          .values({ ...input.values, position })
          .returning({ id: project.id }),
      );
      if (input.translations.length > 0) {
        await tx.insert(txProject).values(input.translations.map((t) => ({ ...t, projectId: created.id })));
      }
      await replaceStacks(tx, created.id, input.stackIds);
      return created.id;
    });
    const record = await findProject(db, id);
    if (!record) throw new Error('Projet créé introuvable');
    return record;
  } catch (error) {
    throw slugTaken(error);
  }
};

/** Renvoie undefined si le projet n'existe pas. stackIds absent = stacks inchangées. */
export const updateProject = async (
  db: Executor,
  id: string,
  patch: Patch<ProjectValues & { position: number }>,
  stackIds?: readonly string[],
): Promise<ProjectRecord | undefined> => {
  const updated = await db.transaction(async (tx) => {
    const rows = await tx
      .update(project)
      .set({ ...definedOnly(patch), updatedAt: new Date() })
      .where(eq(project.id, id))
      .returning({ id: project.id });
    if (rows.length === 0) return false;
    if (stackIds) await replaceStacks(tx, id, stackIds);
    return true;
  });
  return updated ? findProject(db, id) : undefined;
};

/** Renvoie false si le projet n'existe pas. Refusé s'il a encore des tickets ou des labels. */
export const deleteProject = async (db: Executor, id: string): Promise<boolean> => {
  try {
    const rows = await db.delete(project).where(eq(project.id, id)).returning({ id: project.id });
    return rows.length > 0;
  } catch (error) {
    if (isForeignKeyViolation(error)) {
      throw conflict('PROJECT_IN_USE', 'Le projet a encore des tickets ou des labels');
    }
    throw error;
  }
};

export const upsertProjectTranslation = async (
  db: Executor,
  projectId: string,
  values: ProjectTranslationValues,
): Promise<void> => {
  try {
    await db.transaction(async (tx) => {
      await tx
        .insert(txProject)
        .values({ ...values, projectId })
        .onConflictDoUpdate({
          target: [txProject.projectId, txProject.languageCode],
          set: {
            slug: values.slug,
            title: values.title,
            metaTitle: values.metaTitle ?? null,
            metaDescription: values.metaDescription ?? null,
          },
        });
      await tx.update(project).set({ updatedAt: new Date() }).where(eq(project.id, projectId));
    });
  } catch (error) {
    throw slugTaken(error);
  }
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
