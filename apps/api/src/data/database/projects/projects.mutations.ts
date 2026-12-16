import { eq, max } from 'drizzle-orm';
import { conflict, isForeignKeyViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { definedOnly, one, type Patch } from '../helpers.ts';
import { projectSlugTaken, replaceStacks, stackSlugTaken } from './projects.helpers.ts';
import { findProject, findStack } from './projects.queries.ts';
import { project, stack, txProject } from './projects.tables.ts';
import type {
  ProjectRecord,
  ProjectTranslationValues,
  ProjectValues,
  StackRow,
  StackValues,
} from './projects.types.ts';

/* ───────────── Projets ───────────── */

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
    throw projectSlugTaken(error);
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
    throw projectSlugTaken(error);
  }
};

/* ───────────── Stacks ───────────── */

export const createStack = async (db: Executor, values: StackValues): Promise<StackRow> => {
  try {
    return one(await db.insert(stack).values(values).returning());
  } catch (error) {
    throw stackSlugTaken(error);
  }
};

/** Renvoie undefined si la stack n'existe pas. */
export const updateStack = async (
  db: Executor,
  id: string,
  patch: Patch<StackValues>,
): Promise<StackRow | undefined> => {
  const values = definedOnly(patch);
  if (Object.keys(values).length === 0) return findStack(db, id);
  try {
    const [row] = await db.update(stack).set(values).where(eq(stack.id, id)).returning();
    return row;
  } catch (error) {
    throw stackSlugTaken(error);
  }
};

/** Renvoie false si la stack n'existe pas. */
export const deleteStack = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db.delete(stack).where(eq(stack.id, id)).returning({ id: stack.id });
  return rows.length > 0;
};
