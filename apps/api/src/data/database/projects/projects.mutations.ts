import { and, eq, max } from 'drizzle-orm';
import { conflict, isForeignKeyViolation } from '../../../lib/errors.ts';
import type { Executor } from '../client.ts';
import { definedOnly, one, type Patch } from '../helpers.ts';
import {
  blocIds,
  insertAt,
  projectIds,
  projectSlugTaken,
  replaceStacks,
  stackSlugTaken,
  touchProject,
  writeBlocPositions,
} from './projects.helpers.ts';
import { findBloc, findProject, findStack } from './projects.queries.ts';
import { project, projectBloc, stack, txProject, txProjectBloc } from './projects.tables.ts';
import type {
  ProjectBlocRecord,
  ProjectBlocTranslationValues,
  ProjectBlocValues,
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
  patch: Patch<ProjectValues>,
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
      await touchProject(tx, projectId);
    });
  } catch (error) {
    throw projectSlugTaken(error);
  }
};

/** Renvoie false si la traduction n'existe pas. */
export const deleteProjectTranslation = async (
  db: Executor,
  projectId: string,
  languageCode: string,
): Promise<boolean> =>
  db.transaction(async (tx) => {
    const rows = await tx
      .delete(txProject)
      .where(and(eq(txProject.projectId, projectId), eq(txProject.languageCode, languageCode)))
      .returning({ projectId: txProject.projectId });
    if (rows.length === 0) return false;
    await touchProject(tx, projectId);
    return true;
  });

/** Place le projet à l'index voulu et renumérote tous les projets (0..n-1). Undefined si absent. */
export const moveProject = async (
  db: Executor,
  id: string,
  position: number,
): Promise<ProjectRecord | undefined> => {
  const moved = await db.transaction(async (tx) => {
    const ids = await projectIds(tx);
    if (!ids.includes(id)) return false;
    const ordered = insertAt(
      ids.filter((other) => other !== id),
      id,
      position,
    );
    for (const [index, projectId] of ordered.entries()) {
      await tx.update(project).set({ position: index }).where(eq(project.id, projectId));
    }
    return true;
  });
  return moved ? findProject(db, id) : undefined;
};

/* ───────────── Blocs ───────────── */

/** Crée le bloc et ses traductions, à la position voulue (fin de liste par défaut). */
export const createBloc = async (
  db: Executor,
  projectId: string,
  values: ProjectBlocValues,
): Promise<ProjectBlocRecord> => {
  const id = await db.transaction(async (tx) => {
    const ids = await blocIds(tx, projectId);
    const created = one(
      await tx
        .insert(projectBloc)
        .values({ projectId, kind: values.kind, integrationUrl: values.integrationUrl, position: ids.length })
        .returning({ id: projectBloc.id }),
    );
    await tx
      .insert(txProjectBloc)
      .values(values.translations.map((t) => ({ ...t, projectBlocId: created.id })));
    if (values.position !== undefined && values.position < ids.length) {
      await writeBlocPositions(tx, insertAt(ids, created.id, values.position));
    }
    await touchProject(tx, projectId);
    return created.id;
  });
  const record = await findBloc(db, id);
  if (!record) throw new Error('Bloc créé introuvable');
  return record;
};

/** Renvoie undefined si le bloc n'existe pas. */
export const updateBloc = async (
  db: Executor,
  id: string,
  patch: Patch<{ integrationUrl: string | null }>,
): Promise<ProjectBlocRecord | undefined> => {
  const values = definedOnly(patch);
  if (Object.keys(values).length > 0) {
    await db.transaction(async (tx) => {
      const [row] = await tx
        .update(projectBloc)
        .set({ ...values, updatedAt: new Date() })
        .where(eq(projectBloc.id, id))
        .returning({ projectId: projectBloc.projectId });
      if (row) await touchProject(tx, row.projectId);
    });
  }
  return findBloc(db, id);
};

export const upsertBlocTranslation = async (
  db: Executor,
  bloc: { id: string; projectId: string },
  values: ProjectBlocTranslationValues,
): Promise<void> => {
  await db.transaction(async (tx) => {
    await tx
      .insert(txProjectBloc)
      .values({ ...values, projectBlocId: bloc.id })
      .onConflictDoUpdate({
        target: [txProjectBloc.projectBlocId, txProjectBloc.languageCode],
        set: { title: values.title, content: values.content },
      });
    await tx.update(projectBloc).set({ updatedAt: new Date() }).where(eq(projectBloc.id, bloc.id));
    await touchProject(tx, bloc.projectId);
  });
};

/** Renvoie false si la traduction n'existe pas. */
export const deleteBlocTranslation = async (
  db: Executor,
  bloc: { id: string; projectId: string },
  languageCode: string,
): Promise<boolean> =>
  db.transaction(async (tx) => {
    const rows = await tx
      .delete(txProjectBloc)
      .where(and(eq(txProjectBloc.projectBlocId, bloc.id), eq(txProjectBloc.languageCode, languageCode)))
      .returning({ id: txProjectBloc.projectBlocId });
    if (rows.length === 0) return false;
    await touchProject(tx, bloc.projectId);
    return true;
  });

/** Place le bloc à l'index voulu et renumérote les blocs du projet. */
export const moveBloc = async (
  db: Executor,
  bloc: { id: string; projectId: string },
  position: number,
): Promise<ProjectBlocRecord | undefined> => {
  await db.transaction(async (tx) => {
    const others = (await blocIds(tx, bloc.projectId)).filter((id) => id !== bloc.id);
    await writeBlocPositions(tx, insertAt(others, bloc.id, position));
    await touchProject(tx, bloc.projectId);
  });
  return findBloc(db, bloc.id);
};

/** Supprime le bloc puis resserre les positions. Renvoie false s'il n'existe pas. */
export const deleteBloc = async (db: Executor, id: string): Promise<boolean> =>
  db.transaction(async (tx) => {
    const [deleted] = await tx
      .delete(projectBloc)
      .where(eq(projectBloc.id, id))
      .returning({ projectId: projectBloc.projectId });
    if (!deleted) return false;
    await writeBlocPositions(tx, await blocIds(tx, deleted.projectId));
    await touchProject(tx, deleted.projectId);
    return true;
  });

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
