import type { project, stack, txProject } from './projects.tables.ts';

/* ───────────── Projets ───────────── */

export type ProjectRow = typeof project.$inferSelect;
export type ProjectTranslationRow = typeof txProject.$inferSelect;
export type ProjectValues = Omit<typeof project.$inferInsert, 'id' | 'createdAt' | 'updatedAt' | 'position'>;
export type ProjectTranslationValues = Omit<typeof txProject.$inferInsert, 'projectId'>;

/** Projet avec ses traductions et ses stacks. */
export interface ProjectRecord extends ProjectRow {
  translations: ProjectTranslationRow[];
  stackIds: string[];
}

/* ───────────── Stacks ───────────── */

export type StackRow = typeof stack.$inferSelect;
export type StackValues = Omit<typeof stack.$inferInsert, 'id'>;
