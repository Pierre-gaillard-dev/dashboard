import { and, asc, desc, eq, inArray, isNotNull, isNull, ne } from 'drizzle-orm';
import type { Executor } from '../client.ts';
import {
  completeTranslation,
  isCompleteTranslation,
  stacksByProject,
  withBlocTranslations,
  withRelations,
} from './projects.helpers.ts';
import { project, projectBloc, stack, txProject, txProjectBloc } from './projects.tables.ts';
import type {
  DeletedProjectRecord,
  ProjectBlocRecord,
  ProjectRecord,
  PublishedProjectDetailRecord,
  PublishedProjectRecord,
  StackRow,
} from './projects.types.ts';

/* ───────────── Projets ───────────── */

/* Un projet supprimé (`deleted_at` renseignée) n'existe plus pour ces lectures : seules
   `listDeletedProjects` et la restauration le voient encore. */

export const listProjects = async (db: Executor): Promise<ProjectRecord[]> =>
  withRelations(
    db,
    await db
      .select()
      .from(project)
      .where(isNull(project.deletedAt))
      .orderBy(asc(project.position), asc(project.createdAt)),
  );

export const findProject = async (db: Executor, id: string): Promise<ProjectRecord | undefined> => {
  const rows = await db
    .select()
    .from(project)
    .where(and(eq(project.id, id), isNull(project.deletedAt)));
  const [record] = await withRelations(db, rows);
  return record;
};

export const projectExists = async (db: Executor, id: string): Promise<boolean> => {
  const rows = await db
    .select({ id: project.id })
    .from(project)
    .where(and(eq(project.id, id), isNull(project.deletedAt)))
    .limit(1);
  return rows.length > 0;
};

/** Projets supprimés, encore récupérables : le dernier supprimé en premier. */
export const listDeletedProjects = async (db: Executor): Promise<DeletedProjectRecord[]> => {
  const records = await withRelations(
    db,
    await db.select().from(project).where(isNotNull(project.deletedAt)).orderBy(desc(project.deletedAt)),
  );
  return records.flatMap((record) => (record.deletedAt ? [{ ...record, deletedAt: record.deletedAt }] : []));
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

/* ───────────── Blocs ───────────── */

export const listBlocs = async (db: Executor, projectId: string): Promise<ProjectBlocRecord[]> =>
  withBlocTranslations(
    db,
    await db
      .select()
      .from(projectBloc)
      .where(eq(projectBloc.projectId, projectId))
      .orderBy(asc(projectBloc.position)),
  );

export const findBloc = async (db: Executor, id: string): Promise<ProjectBlocRecord | undefined> => {
  const rows = await db.select().from(projectBloc).where(eq(projectBloc.id, id));
  const [record] = await withBlocTranslations(db, rows);
  return record;
};

/* ───────────── Portfolio (projets publiés) ───────────── */

/** Projets publics avec une traduction complète dans la langue, et leurs stacks. */
const publishedProjects = async (
  db: Executor,
  languageCode: string,
  slug?: string,
): Promise<PublishedProjectRecord[]> => {
  const rows = await db
    .select({ project, translation: txProject })
    .from(project)
    .innerJoin(
      txProject,
      and(
        eq(txProject.projectId, project.id),
        eq(txProject.languageCode, languageCode),
        completeTranslation,
        slug === undefined ? undefined : eq(txProject.slug, slug),
      ),
    )
    .where(and(eq(project.isPublic, true), isNull(project.deletedAt)))
    .orderBy(asc(project.position), asc(project.createdAt));
  const stacks = await stacksByProject(
    db,
    rows.map((r) => r.project.id),
  );
  return rows.flatMap(({ project: p, translation }) =>
    isCompleteTranslation(translation) ? [{ project: p, translation, stacks: stacks.get(p.id) ?? [] }] : [],
  );
};

export const listPublishedProjects = (
  db: Executor,
  languageCode: string,
): Promise<PublishedProjectRecord[]> => publishedProjects(db, languageCode);

/** Projet publié par son slug dans la langue, avec ses blocs traduits et ses autres langues publiées. */
export const findPublishedProject = async (
  db: Executor,
  languageCode: string,
  slug: string,
): Promise<PublishedProjectDetailRecord | undefined> => {
  const [published] = await publishedProjects(db, languageCode, slug);
  if (!published) return undefined;
  const projectId = published.project.id;
  const [blocs, alternates] = await Promise.all([
    db
      .select({ bloc: projectBloc, translation: txProjectBloc })
      .from(projectBloc)
      .innerJoin(
        txProjectBloc,
        and(eq(txProjectBloc.projectBlocId, projectBloc.id), eq(txProjectBloc.languageCode, languageCode)),
      )
      .where(eq(projectBloc.projectId, projectId))
      .orderBy(asc(projectBloc.position)),
    db
      .select({ languageCode: txProject.languageCode, slug: txProject.slug })
      .from(txProject)
      .where(
        and(
          eq(txProject.projectId, projectId),
          ne(txProject.languageCode, languageCode),
          completeTranslation,
        ),
      )
      .orderBy(asc(txProject.languageCode)),
  ]);
  return { ...published, blocs, alternates };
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
