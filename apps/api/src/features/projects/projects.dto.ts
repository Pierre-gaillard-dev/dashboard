import type { Project } from '@dashboard/shared';
import type { ProjectRecord } from '../../data/database/projects/projects.types.ts';

export const toProjectDto = (p: ProjectRecord): Project => ({
  id: p.id,
  coverUrl: p.coverUrl,
  githubUrl: p.githubUrl,
  prodUrl: p.prodUrl,
  isPublic: p.isPublic,
  isFeatured: p.isFeatured,
  position: p.position,
  startDate: p.startDate,
  endDate: p.endDate,
  stackIds: p.stackIds,
  translations: p.translations.map((t) => ({
    languageCode: t.languageCode,
    slug: t.slug,
    title: t.title,
    metaTitle: t.metaTitle,
    metaDescription: t.metaDescription,
  })),
  createdAt: p.createdAt.toISOString(),
  updatedAt: p.updatedAt.toISOString(),
});
