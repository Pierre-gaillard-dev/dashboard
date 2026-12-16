import { getPortfolioProjectRoute, listPortfolioProjectsRoute } from '@dashboard/shared';
import { languageExists } from '../../data/database/core/core.queries.ts';
import {
  findPublishedProject,
  listPublishedProjects,
} from '../../data/database/projects/projects.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { toPortfolioProjectDto, toPortfolioProjectSummaryDto } from './portfolio.dto.ts';

/** Lecture seule des projets publiés. Protégé par requirePortfolioKey (monté dans app.ts). */
export const portfolioRoutes = ({ db, config }: Deps) => {
  /** Langue demandée, ou langue par défaut de l'API. */
  const resolveLanguage = async (lang: string | undefined) => {
    const code = lang ?? config.defaultLanguage;
    if (!(await languageExists(db, code))) throw notFound('Langue');
    return code;
  };

  return createRouter()
    .openapi(listPortfolioProjectsRoute, async (c) => {
      const lang = await resolveLanguage(c.req.valid('query').lang);
      return c.json((await listPublishedProjects(db, lang)).map(toPortfolioProjectSummaryDto), 200);
    })

    .openapi(getPortfolioProjectRoute, async (c) => {
      const lang = await resolveLanguage(c.req.valid('query').lang);
      const project = await findPublishedProject(db, lang, c.req.valid('param').slug);
      if (!project) throw notFound('Projet');
      return c.json(toPortfolioProjectDto(project), 200);
    });
};
