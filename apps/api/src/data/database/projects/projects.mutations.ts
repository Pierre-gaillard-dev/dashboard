import { and, eq, inArray, isNotNull, isNull, lte } from 'drizzle-orm';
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
import { label, status, ticket } from '../tickets/tickets.tables.ts';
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
      const position = (await projectIds(tx)).length;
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

/**
 * Termine le projet : pose sa date de fin et, si `archive`, archive ses tickets ouverts (premier
 * niveau, non archivés, à faire ou en cours). Renvoie les tickets archivés, ou undefined si le
 * projet n'existe pas.
 */
export const finishProject = async (
  db: Executor,
  id: string,
  endDate: string,
  archive: boolean,
): Promise<{ project: ProjectRecord; archivedTicketIds: string[] } | undefined> => {
  const archived = await db.transaction(async (tx) => {
    const now = new Date();
    const rows = await tx
      .update(project)
      .set({ endDate, updatedAt: now })
      .where(and(eq(project.id, id), isNull(project.deletedAt)))
      .returning({ id: project.id });
    if (rows.length === 0) return undefined;
    if (!archive) return [];
    const open = tx
      .select({ id: status.id })
      .from(status)
      .where(inArray(status.category, ['todo', 'in_progress']));
    const tickets = await tx
      .update(ticket)
      .set({ isArchived: true, updatedAt: now })
      .where(
        and(
          eq(ticket.projectId, id),
          isNull(ticket.parentId),
          eq(ticket.isArchived, false),
          inArray(ticket.statusId, open),
        ),
      )
      .returning({ id: ticket.id });
    return tickets.map((row) => row.id);
  });
  if (!archived) return undefined;
  const finished = await findProject(db, id);
  return finished ? { project: finished, archivedTicketIds: archived } : undefined;
};

/**
 * Défait la fin d'un projet : remet `endDate` et sort des archives ceux de ses tickets que
 * `ticketIds` cite. Renvoie undefined si le projet n'existe pas.
 */
export const reopenProject = async (
  db: Executor,
  id: string,
  endDate: string | null,
  ticketIds: readonly string[],
): Promise<ProjectRecord | undefined> => {
  const reopened = await db.transaction(async (tx) => {
    const now = new Date();
    const rows = await tx
      .update(project)
      .set({ endDate, updatedAt: now })
      .where(and(eq(project.id, id), isNull(project.deletedAt)))
      .returning({ id: project.id });
    if (rows.length === 0) return false;
    if (ticketIds.length > 0) {
      await tx
        .update(ticket)
        .set({ isArchived: false, updatedAt: now })
        .where(and(eq(ticket.projectId, id), inArray(ticket.id, [...ticketIds])));
    }
    return true;
  });
  return reopened ? findProject(db, id) : undefined;
};

/** Donne aux projets leur rang dans cette liste (0..n-1). */
const writeProjectPositions = async (db: Executor, orderedIds: readonly string[]) => {
  for (const [position, projectId] of orderedIds.entries()) {
    await db.update(project).set({ position }).where(eq(project.id, projectId));
  }
};

/**
 * Supprime le projet sans rien effacer : il sort de l'ordre et garde son rang, pour y revenir.
 * Renvoie false s'il n'existe pas, ou s'il est déjà supprimé.
 */
export const deleteProject = async (db: Executor, id: string, now: Date): Promise<boolean> =>
  db.transaction(async (tx) => {
    const rows = await tx
      .update(project)
      .set({ deletedAt: now })
      .where(and(eq(project.id, id), isNull(project.deletedAt)))
      .returning({ id: project.id });
    if (rows.length === 0) return false;
    await writeProjectPositions(tx, await projectIds(tx));
    return true;
  });

/** Remet un projet supprimé à son rang d'avant, borné. Undefined s'il n'est pas supprimé. */
export const restoreProject = async (db: Executor, id: string): Promise<ProjectRecord | undefined> => {
  const restored = await db.transaction(async (tx) => {
    const [row] = await tx
      .update(project)
      .set({ deletedAt: null })
      .where(and(eq(project.id, id), isNotNull(project.deletedAt)))
      .returning({ position: project.position });
    if (!row) return false;
    const others = (await projectIds(tx)).filter((other) => other !== id);
    await writeProjectPositions(tx, insertAt(others, id, row.position));
    return true;
  });
  return restored ? findProject(db, id) : undefined;
};

/**
 * Efface pour de bon les projets supprimés jusqu'à `before`, avec leurs tickets et leurs labels.
 * Leurs traductions, blocs et stacks partent en cascade. Renvoie le nombre de projets effacés.
 */
export const purgeDeletedProjects = async (db: Executor, before: Date): Promise<number> =>
  db.transaction(async (tx) => {
    const rows = await tx
      .select({ id: project.id })
      .from(project)
      .where(and(isNotNull(project.deletedAt), lte(project.deletedAt, before)));
    const ids = rows.map((row) => row.id);
    if (ids.length === 0) return 0;
    await tx.delete(ticket).where(inArray(ticket.projectId, ids));
    await tx.delete(label).where(inArray(label.projectId, ids));
    await tx.delete(project).where(inArray(project.id, ids));
    return ids.length;
  });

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
    await writeProjectPositions(tx, ordered);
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
