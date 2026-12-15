import {
  createProjectRoute,
  deleteProjectRoute,
  getProjectRoute,
  listProjectsRoute,
  type Project,
  updateProjectRoute,
  upsertProjectTranslationRoute,
} from '@dashboard/shared';
import { languageExists, listLanguages } from '../../data/database/core/languages.ts';
import {
  createProject,
  deleteProject,
  findProject,
  findTakenSlugs,
  listProjects,
  type ProjectRecord,
  updateProject,
  upsertProjectTranslation,
} from '../../data/database/projects/projects.ts';
import { findMissingStackIds } from '../../data/database/projects/stacks.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound, unprocessable } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { slugify } from '../../lib/slug.ts';

type Db = Deps['db'];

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

/** Règle de publication : chaque traduction doit avoir metaTitle et metaDescription. */
const assertPublishable = (
  translations: readonly { metaTitle: string | null; metaDescription: string | null }[],
) => {
  if (translations.length === 0 || translations.some((t) => !t.metaTitle || !t.metaDescription)) {
    throw unprocessable(
      'PUBLICATION_INCOMPLETE',
      'Pour publier, chaque traduction doit avoir un metaTitle et une metaDescription',
    );
  }
};

const assertStacksExist = async (db: Db, stackIds: readonly string[]) => {
  const missing = await findMissingStackIds(db, stackIds);
  if (missing.length > 0) throw unprocessable('UNKNOWN_STACK', `Stacks inconnues : ${missing.join(', ')}`);
};

/** Premier slug libre dans la langue : base, base-2, base-3… */
const freeSlug = async (db: Db, languageCode: string, base: string): Promise<string> => {
  const candidates = [base, ...Array.from({ length: 49 }, (_, i) => `${base}-${i + 2}`)];
  const taken = await findTakenSlugs(db, languageCode, candidates);
  const free = candidates.find((slug) => !taken.has(slug));
  if (!free) throw unprocessable('SLUG_UNAVAILABLE', `Aucun slug libre pour « ${base} »`);
  return free;
};

export const projectsRoutes = ({ db }: Deps) =>
  createRouter()
    .openapi(listProjectsRoute, async (c) => c.json((await listProjects(db)).map(toProjectDto), 200))

    .openapi(getProjectRoute, async (c) => {
      const project = await findProject(db, c.req.valid('param').id);
      if (!project) throw notFound('Projet');
      return c.json(toProjectDto(project), 200);
    })

    .openapi(createProjectRoute, async (c) => {
      const { name, stackIds = [], ...values } = c.req.valid('json');
      await assertStacksExist(db, stackIds);

      // Le nom remplit le titre et le slug de chaque langue disponible.
      const base = slugify(name);
      const translations = await Promise.all(
        (await listLanguages(db)).map(async ({ code }) => ({
          languageCode: code,
          title: name,
          slug: await freeSlug(db, code, base),
        })),
      );

      const project = await createProject(db, { values, translations, stackIds });
      return c.json(toProjectDto(project), 201);
    })

    .openapi(updateProjectRoute, async (c) => {
      const { id } = c.req.valid('param');
      const { stackIds, ...values } = c.req.valid('json');

      const current = await findProject(db, id);
      if (!current) throw notFound('Projet');
      if (values.isPublic === true) assertPublishable(current.translations);
      if (stackIds) await assertStacksExist(db, stackIds);

      const project = await updateProject(db, id, values, stackIds);
      if (!project) throw notFound('Projet');
      return c.json(toProjectDto(project), 200);
    })

    .openapi(deleteProjectRoute, async (c) => {
      if (!(await deleteProject(db, c.req.valid('param').id))) throw notFound('Projet');
      return c.body(null, 204);
    })

    .openapi(upsertProjectTranslationRoute, async (c) => {
      const { id, languageCode } = c.req.valid('param');
      const body = c.req.valid('json');

      const current = await findProject(db, id);
      if (!current) throw notFound('Projet');
      if (!(await languageExists(db, languageCode))) throw notFound('Langue');

      const translation = {
        languageCode,
        slug: body.slug,
        title: body.title,
        metaTitle: body.metaTitle ?? null,
        metaDescription: body.metaDescription ?? null,
      };
      if (current.isPublic) {
        // Un projet publié doit le rester avec des meta complètes.
        assertPublishable([
          ...current.translations.filter((t) => t.languageCode !== languageCode),
          translation,
        ]);
      }

      await upsertProjectTranslation(db, id, translation);
      const project = await findProject(db, id);
      if (!project) throw notFound('Projet');
      return c.json(toProjectDto(project), 200);
    });
