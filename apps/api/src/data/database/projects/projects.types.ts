import type { project, projectBloc, stack, txProject, txProjectBloc } from './projects.tables.ts';

/* ───────────── Projets ───────────── */

export type ProjectRow = typeof project.$inferSelect;
export type ProjectTranslationRow = typeof txProject.$inferSelect;
export type ProjectValues = Omit<
  typeof project.$inferInsert,
  'id' | 'createdAt' | 'updatedAt' | 'position' | 'deletedAt'
>;
export type ProjectTranslationValues = Omit<typeof txProject.$inferInsert, 'projectId'>;

/** Projet avec ses traductions et ses stacks. */
export interface ProjectRecord extends ProjectRow {
  translations: ProjectTranslationRow[];
  stackIds: string[];
}

/** Projet supprimé : sa date de suppression est connue. */
export type DeletedProjectRecord = ProjectRecord & { deletedAt: Date };

/** Traduction publiable : metaTitle et metaDescription remplies. */
export type CompleteProjectTranslationRow = ProjectTranslationRow & {
  metaTitle: string;
  metaDescription: string;
};

/* ───────────── Blocs ───────────── */

export type ProjectBlocRow = typeof projectBloc.$inferSelect;
export type ProjectBlocTranslationRow = typeof txProjectBloc.$inferSelect;
export type ProjectBlocTranslationValues = Omit<typeof txProjectBloc.$inferInsert, 'projectBlocId'>;

export interface ProjectBlocValues {
  kind: ProjectBlocRow['kind'];
  integrationUrl: string | null;
  /** Index visé ; absent = fin de liste. */
  position?: number | undefined;
  translations: ProjectBlocTranslationValues[];
}

/** Bloc avec ses traductions. */
export interface ProjectBlocRecord extends ProjectBlocRow {
  translations: ProjectBlocTranslationRow[];
}

/* ───────────── Portfolio (projets publiés) ───────────── */

export interface PublishedProjectRecord {
  project: ProjectRow;
  translation: CompleteProjectTranslationRow;
  stacks: StackRow[];
}

export interface PublishedProjectDetailRecord extends PublishedProjectRecord {
  /** Blocs traduits dans la langue demandée, dans l'ordre. */
  blocs: { bloc: ProjectBlocRow; translation: ProjectBlocTranslationRow }[];
  /** Autres langues dans lesquelles le projet est publié. */
  alternates: { languageCode: string; slug: string }[];
}

/* ───────────── Stacks ───────────── */

export type StackRow = typeof stack.$inferSelect;
export type StackValues = Omit<typeof stack.$inferInsert, 'id'>;
