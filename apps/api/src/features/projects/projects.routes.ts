import {
  createProjectBlocRoute,
  createProjectRoute,
  createStackRoute,
  deleteProjectBlocRoute,
  deleteProjectBlocTranslationRoute,
  deleteProjectRoute,
  deleteProjectTranslationRoute,
  deleteStackRoute,
  finishProjectRoute,
  getProjectRoute,
  listDeletedProjectsRoute,
  listProjectBlocsRoute,
  listProjectsRoute,
  listStacksRoute,
  moveProjectBlocRoute,
  moveProjectRoute,
  reopenProjectRoute,
  restoreProjectRoute,
  updateProjectBlocRoute,
  updateProjectRoute,
  updateStackRoute,
  upsertProjectBlocTranslationRoute,
  upsertProjectTranslationRoute,
} from '@dashboard/shared';
import { languageExists, listLanguages } from '../../data/database/core/core.queries.ts';
import {
  createBloc,
  createProject,
  createStack,
  deleteBloc,
  deleteBlocTranslation,
  deleteProject,
  deleteProjectTranslation,
  deleteStack,
  finishProject,
  moveBloc,
  moveProject,
  reopenProject,
  restoreProject,
  updateBloc,
  updateProject,
  updateStack,
  upsertBlocTranslation,
  upsertProjectTranslation,
} from '../../data/database/projects/projects.mutations.ts';
import {
  findBloc,
  findProject,
  listBlocs,
  listDeletedProjects,
  listProjects,
  listStacks,
} from '../../data/database/projects/projects.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound, unprocessable } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { slugify } from '../../lib/slug.ts';
import { toDeletedProjectDto, toProjectBlocDto, toProjectDetailDto, toProjectDto } from './projects.dto.ts';
import {
  assertHasIntegration,
  assertPublishable,
  assertStacksExist,
  assertStillPublishable,
  assertTranslationLanguages,
  freeSlug,
} from './projects.helpers.ts';

export const projectsRoutes = ({ db, config }: Deps) => {
  const requireProject = async (id: string) => {
    const project = await findProject(db, id);
    if (!project) throw notFound('Projet');
    return project;
  };

  const requireBloc = async (id: string) => {
    const bloc = await findBloc(db, id);
    if (!bloc) throw notFound('Bloc');
    return bloc;
  };

  return (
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

      // Avant `/projects/{id}` : « deleted » n'est pas un identifiant.
      .openapi(listDeletedProjectsRoute, async (c) =>
        c.json((await listDeletedProjects(db)).map(toDeletedProjectDto), 200),
      )

      .openapi(getProjectRoute, async (c) => {
        const project = await requireProject(c.req.valid('param').id);
        return c.json(toProjectDetailDto(project, await listBlocs(db, project.id)), 200);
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

        const current = await requireProject(id);
        if (values.isPublic === true) assertPublishable(current.translations);
        if (stackIds) await assertStacksExist(db, stackIds);

        const project = await updateProject(db, id, values, stackIds);
        if (!project) throw notFound('Projet');
        return c.json(toProjectDto(project), 200);
      })

      .openapi(moveProjectRoute, async (c) => {
        const project = await moveProject(db, c.req.valid('param').id, c.req.valid('json').position);
        if (!project) throw notFound('Projet');
        return c.json(toProjectDto(project), 200);
      })

      .openapi(deleteProjectRoute, async (c) => {
        if (!(await deleteProject(db, c.req.valid('param').id, new Date()))) throw notFound('Projet');
        return c.body(null, 204);
      })

      .openapi(restoreProjectRoute, async (c) => {
        const project = await restoreProject(db, c.req.valid('param').id);
        if (!project) throw notFound('Projet');
        return c.json(toProjectDto(project), 200);
      })

      .openapi(finishProjectRoute, async (c) => {
        const { endDate, archiveOpenTickets } = c.req.valid('json');
        const finished = await finishProject(db, c.req.valid('param').id, endDate, archiveOpenTickets);
        if (!finished) throw notFound('Projet');
        return c.json(
          { project: toProjectDto(finished.project), archivedTicketIds: finished.archivedTicketIds },
          200,
        );
      })

      .openapi(reopenProjectRoute, async (c) => {
        const { endDate, ticketIds } = c.req.valid('json');
        const project = await reopenProject(db, c.req.valid('param').id, endDate, ticketIds);
        if (!project) throw notFound('Projet');
        return c.json(toProjectDto(project), 200);
      })

      /* ───────────── Traductions d'un projet ───────────── */

      .openapi(upsertProjectTranslationRoute, async (c) => {
        const { id, languageCode } = c.req.valid('param');
        const body = c.req.valid('json');

        const current = await requireProject(id);
        if (!(await languageExists(db, languageCode))) throw notFound('Langue');

        const translation = {
          languageCode,
          slug: body.slug,
          title: body.title,
          metaTitle: body.metaTitle ?? null,
          metaDescription: body.metaDescription ?? null,
        };
        assertStillPublishable(current.isPublic, [
          ...current.translations.filter((t) => t.languageCode !== languageCode),
          translation,
        ]);

        await upsertProjectTranslation(db, id, translation);
        return c.json(toProjectDto(await requireProject(id)), 200);
      })

      .openapi(deleteProjectTranslationRoute, async (c) => {
        const { id, languageCode } = c.req.valid('param');
        const current = await requireProject(id);
        if (!current.translations.some((t) => t.languageCode === languageCode)) throw notFound('Traduction');
        if (languageCode === config.defaultLanguage) {
          throw unprocessable(
            'REFERENCE_TRANSLATION',
            `La traduction dans la langue par défaut (${config.defaultLanguage}) ne peut pas être supprimée`,
          );
        }
        assertStillPublishable(
          current.isPublic,
          current.translations.filter((t) => t.languageCode !== languageCode),
        );

        await deleteProjectTranslation(db, id, languageCode);
        return c.json(toProjectDto(await requireProject(id)), 200);
      })

      /* ───────────── Blocs ───────────── */

      .openapi(listProjectBlocsRoute, async (c) => {
        const project = await requireProject(c.req.valid('param').id);
        return c.json((await listBlocs(db, project.id)).map(toProjectBlocDto), 200);
      })

      .openapi(createProjectBlocRoute, async (c) => {
        const project = await requireProject(c.req.valid('param').id);
        const body = c.req.valid('json');
        await assertTranslationLanguages(
          db,
          body.translations.map((t) => t.languageCode),
        );

        const bloc = await createBloc(db, project.id, {
          kind: body.kind,
          integrationUrl: body.kind === 'text' ? null : body.integrationUrl,
          position: body.position,
          translations: body.translations,
        });
        return c.json(toProjectBlocDto(bloc), 201);
      })

      .openapi(updateProjectBlocRoute, async (c) => {
        const { id } = c.req.valid('param');
        const patch = c.req.valid('json');
        const current = await requireBloc(id);
        if (patch.integrationUrl !== undefined) assertHasIntegration(current.kind);

        const bloc = await updateBloc(db, id, patch);
        if (!bloc) throw notFound('Bloc');
        return c.json(toProjectBlocDto(bloc), 200);
      })

      .openapi(upsertProjectBlocTranslationRoute, async (c) => {
        const { id, languageCode } = c.req.valid('param');
        const bloc = await requireBloc(id);
        if (!(await languageExists(db, languageCode))) throw notFound('Langue');

        await upsertBlocTranslation(db, bloc, { languageCode, ...c.req.valid('json') });
        return c.json(toProjectBlocDto(await requireBloc(id)), 200);
      })

      .openapi(deleteProjectBlocTranslationRoute, async (c) => {
        const { id, languageCode } = c.req.valid('param');
        const bloc = await requireBloc(id);
        if (!bloc.translations.some((t) => t.languageCode === languageCode)) throw notFound('Traduction');
        if (bloc.translations.length === 1) {
          throw unprocessable('LAST_TRANSLATION', 'Un bloc doit garder au moins une traduction');
        }

        await deleteBlocTranslation(db, bloc, languageCode);
        return c.json(toProjectBlocDto(await requireBloc(id)), 200);
      })

      .openapi(moveProjectBlocRoute, async (c) => {
        const current = await requireBloc(c.req.valid('param').id);
        const bloc = await moveBloc(db, current, c.req.valid('json').position);
        if (!bloc) throw notFound('Bloc');
        return c.json(toProjectBlocDto(bloc), 200);
      })

      .openapi(deleteProjectBlocRoute, async (c) => {
        if (!(await deleteBloc(db, c.req.valid('param').id))) throw notFound('Bloc');
        return c.body(null, 204);
      })
  );
};
