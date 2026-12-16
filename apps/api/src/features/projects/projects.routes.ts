import {
  createProjectRoute,
  createStackRoute,
  deleteProjectRoute,
  deleteStackRoute,
  getProjectRoute,
  listProjectsRoute,
  listStacksRoute,
  updateProjectRoute,
  updateStackRoute,
  upsertProjectTranslationRoute,
} from '@dashboard/shared';
import { languageExists, listLanguages } from '../../data/database/core/core.queries.ts';
import {
  createProject,
  createStack,
  deleteProject,
  deleteStack,
  updateProject,
  updateStack,
  upsertProjectTranslation,
} from '../../data/database/projects/projects.mutations.ts';
import { findProject, listProjects, listStacks } from '../../data/database/projects/projects.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { slugify } from '../../lib/slug.ts';
import { toProjectDto } from './projects.dto.ts';
import { assertPublishable, assertStacksExist, freeSlug } from './projects.helpers.ts';

export const projectsRoutes = ({ db }: Deps) =>
  createRouter()
    /* ───────────── Stacks ───────────── */

    .openapi(listStacksRoute, async (c) => c.json(await listStacks(db), 200))

    .openapi(createStackRoute, async (c) => c.json(await createStack(db, c.req.valid('json')), 201))

    .openapi(updateStackRoute, async (c) => {
      const row = await updateStack(db, c.req.valid('param').id, c.req.valid('json'));
      if (!row) throw notFound('Stack');
      return c.json(row, 200);
    })

    .openapi(deleteStackRoute, async (c) => {
      if (!(await deleteStack(db, c.req.valid('param').id))) throw notFound('Stack');
      return c.body(null, 204);
    })

    /* ───────────── Projets ───────────── */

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
