import type { Project, ProjectBloc, ProjectDetail } from '@dashboard/shared';
import type { ProjectBlocRecord, ProjectRecord } from '../../data/database/projects/projects.types.ts';

export const toProjectDto = (p: ProjectRecord): Project => ({
  id: p.id,
  color: p.color,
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

export const toProjectBlocDto = (b: ProjectBlocRecord): ProjectBloc => ({
  id: b.id,
  projectId: b.projectId,
  kind: b.kind,
  position: b.position,
  integrationUrl: b.integrationUrl,
  translations: b.translations.map((t) => ({
    languageCode: t.languageCode,
    title: t.title,
    content: t.content,
  })),
  createdAt: b.createdAt.toISOString(),
  updatedAt: b.updatedAt.toISOString(),
});

export const toProjectDetailDto = (p: ProjectRecord, blocs: ProjectBlocRecord[]): ProjectDetail => ({
  ...toProjectDto(p),
  blocs: blocs.map(toProjectBlocDto),
});
