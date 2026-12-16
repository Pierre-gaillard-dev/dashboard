import type { PortfolioProject, PortfolioProjectSummary } from '@dashboard/shared';
import type {
  PublishedProjectDetailRecord,
  PublishedProjectRecord,
} from '../../data/database/projects/projects.types.ts';

export const toPortfolioProjectSummaryDto = ({
  project: p,
  translation: t,
  stacks,
}: PublishedProjectRecord): PortfolioProjectSummary => ({
  id: p.id,
  languageCode: t.languageCode,
  slug: t.slug,
  title: t.title,
  metaTitle: t.metaTitle,
  metaDescription: t.metaDescription,
  coverUrl: p.coverUrl,
  githubUrl: p.githubUrl,
  prodUrl: p.prodUrl,
  isFeatured: p.isFeatured,
  position: p.position,
  startDate: p.startDate,
  endDate: p.endDate,
  stacks: stacks.map((s) => ({ title: s.title, slug: s.slug, color: s.color })),
});

export const toPortfolioProjectDto = (record: PublishedProjectDetailRecord): PortfolioProject => ({
  ...toPortfolioProjectSummaryDto(record),
  blocs: record.blocs.map(({ bloc, translation }) => ({
    id: bloc.id,
    kind: bloc.kind,
    integrationUrl: bloc.integrationUrl,
    title: translation.title,
    content: translation.content,
  })),
  alternates: record.alternates,
});
