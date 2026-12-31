import { createRoute, z } from '@hono/zod-openapi';
import { API_PREFIX, IdParamsSchema } from '../schemas/common.ts';
import {
  DeletedProjectSchema,
  MoveSchema,
  ProjectBlocCreateSchema,
  ProjectBlocSchema,
  ProjectBlocTranslationUpsertSchema,
  ProjectBlocUpdateSchema,
  ProjectCreateSchema,
  ProjectDetailSchema,
  ProjectFinishSchema,
  ProjectFinishedSchema,
  ProjectReopenSchema,
  ProjectSchema,
  ProjectTranslationParamsSchema,
  ProjectTranslationUpsertSchema,
  ProjectUpdateSchema,
  StackCreateSchema,
  StackSchema,
  StackUpdateSchema,
} from '../schemas/projects.ts';
import { errors, jsonBody, jsonContent, noContent } from './helpers.ts';

/* ───────────── Stacks ───────────── */

export const listStacksRoute = createRoute({
  operationId: 'listStacks',
  method: 'get',
  path: `${API_PREFIX}/stacks`,
  tags: ['projects'],
  summary: 'Lister les stacks',
  responses: { 200: jsonContent(z.array(StackSchema), 'Stacks') },
});

export const createStackRoute = createRoute({
  operationId: 'createStack',
  method: 'post',
  path: `${API_PREFIX}/stacks`,
  tags: ['projects'],
  summary: 'Créer une stack',
  request: { body: jsonBody(StackCreateSchema) },
  responses: { 201: jsonContent(StackSchema, 'Stack créée'), 400: errors[400], 409: errors[409] },
});

export const updateStackRoute = createRoute({
  operationId: 'updateStack',
  method: 'patch',
  path: `${API_PREFIX}/stacks/{id}`,
  tags: ['projects'],
  summary: 'Modifier une stack',
  request: { params: IdParamsSchema, body: jsonBody(StackUpdateSchema) },
  responses: {
    200: jsonContent(StackSchema, 'Stack modifiée'),
    400: errors[400],
    404: errors[404],
    409: errors[409],
  },
});

export const deleteStackRoute = createRoute({
  operationId: 'deleteStack',
  method: 'delete',
  path: `${API_PREFIX}/stacks/{id}`,
  tags: ['projects'],
  summary: 'Supprimer une stack (la retire des projets)',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

/* ───────────── Projects ───────────── */

export const listProjectsRoute = createRoute({
  operationId: 'listProjects',
  method: 'get',
  path: `${API_PREFIX}/projects`,
  tags: ['projects'],
  summary: 'Lister les projets (triés par position)',
  description: 'Sans les projets supprimés.',
  responses: { 200: jsonContent(z.array(ProjectSchema), 'Projets') },
});

export const listDeletedProjectsRoute = createRoute({
  operationId: 'listDeletedProjects',
  method: 'get',
  path: `${API_PREFIX}/projects/deleted`,
  tags: ['projects'],
  summary: 'Lister les projets supprimés, encore récupérables',
  description: 'Le dernier supprimé en premier.',
  responses: { 200: jsonContent(z.array(DeletedProjectSchema), 'Projets supprimés') },
});

export const getProjectRoute = createRoute({
  operationId: 'getProject',
  method: 'get',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Lire un projet, avec ses blocs',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(ProjectDetailSchema, 'Projet et blocs ordonnés'), 404: errors[404] },
});

export const createProjectRoute = createRoute({
  operationId: 'createProject',
  method: 'post',
  path: `${API_PREFIX}/projects`,
  tags: ['projects'],
  summary: 'Créer un projet',
  description:
    'Le nom remplit le titre et le slug de chaque langue disponible. Le projet est créé privé, en dernière position.',
  request: { body: jsonBody(ProjectCreateSchema) },
  responses: {
    201: jsonContent(ProjectSchema, 'Projet créé'),
    400: errors[400],
    409: errors[409],
    422: errors[422],
  },
});

export const updateProjectRoute = createRoute({
  operationId: 'updateProject',
  method: 'patch',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Modifier un projet',
  description:
    'Publier (isPublic = true) exige au moins une traduction complète (metaTitle et metaDescription). L’ordre se change avec /move.',
  request: { params: IdParamsSchema, body: jsonBody(ProjectUpdateSchema) },
  responses: {
    200: jsonContent(ProjectSchema, 'Projet modifié'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const deleteProjectRoute = createRoute({
  operationId: 'deleteProject',
  method: 'delete',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Supprimer un projet',
  description:
    'Le projet part avec ses tickets, ses labels et ses blocs. Il reste récupérable 30 jours (`restoreProject`), puis il est effacé pour de bon. Entre-temps il n’apparaît plus nulle part, portfolio compris, et ses adresses de page restent réservées.',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

export const restoreProjectRoute = createRoute({
  operationId: 'restoreProject',
  method: 'post',
  path: `${API_PREFIX}/projects/{id}/restore`,
  tags: ['projects'],
  summary: 'Restaurer un projet supprimé',
  description: 'Il revient à sa place dans l’ordre, avec ses tickets et sa visibilité d’avant.',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(ProjectSchema, 'Projet restauré'), 404: errors[404] },
});

export const finishProjectRoute = createRoute({
  operationId: 'finishProject',
  method: 'post',
  path: `${API_PREFIX}/projects/{id}/finish`,
  tags: ['projects'],
  summary: 'Terminer un projet',
  description:
    'Pose la date de fin et, si demandé, archive d’un coup les tickets de premier niveau à faire ou en cours. Tout passe, ou rien.',
  request: { params: IdParamsSchema, body: jsonBody(ProjectFinishSchema) },
  responses: {
    200: jsonContent(ProjectFinishedSchema, 'Projet terminé, avec les tickets archivés par cet appel'),
    400: errors[400],
    404: errors[404],
  },
});

export const reopenProjectRoute = createRoute({
  operationId: 'reopenProject',
  method: 'post',
  path: `${API_PREFIX}/projects/{id}/reopen`,
  tags: ['projects'],
  summary: 'Défaire la fin d’un projet',
  description:
    'Remet la date de fin donnée (null = en cours) et sort des archives les tickets cités. Un ticket d’un autre projet est ignoré.',
  request: { params: IdParamsSchema, body: jsonBody(ProjectReopenSchema) },
  responses: {
    200: jsonContent(ProjectSchema, 'Projet remis comme avant'),
    400: errors[400],
    404: errors[404],
  },
});

export const upsertProjectTranslationRoute = createRoute({
  operationId: 'upsertProjectTranslation',
  method: 'put',
  path: `${API_PREFIX}/projects/{id}/translations/{languageCode}`,
  tags: ['projects'],
  summary: 'Créer ou remplacer la traduction d’un projet',
  request: { params: ProjectTranslationParamsSchema, body: jsonBody(ProjectTranslationUpsertSchema) },
  responses: {
    200: jsonContent(ProjectSchema, 'Projet avec ses traductions à jour'),
    400: errors[400],
    404: errors[404],
    409: errors[409],
    422: errors[422],
  },
});

export const moveProjectRoute = createRoute({
  operationId: 'moveProject',
  method: 'post',
  path: `${API_PREFIX}/projects/{id}/move`,
  tags: ['projects'],
  summary: 'Déplacer un projet dans l’ordre d’affichage',
  description: 'Les positions des autres projets sont renumérotées (0..n-1).',
  request: { params: IdParamsSchema, body: jsonBody(MoveSchema) },
  responses: { 200: jsonContent(ProjectSchema, 'Projet déplacé'), 400: errors[400], 404: errors[404] },
});

export const deleteProjectTranslationRoute = createRoute({
  operationId: 'deleteProjectTranslation',
  method: 'delete',
  path: `${API_PREFIX}/projects/{id}/translations/{languageCode}`,
  tags: ['projects'],
  summary: 'Supprimer la traduction d’un projet',
  description:
    'Refusé (422) pour la langue par défaut de l’API, ou si un projet publié n’aurait plus de traduction complète.',
  request: { params: ProjectTranslationParamsSchema },
  responses: {
    200: jsonContent(ProjectSchema, 'Projet sans cette traduction'),
    404: errors[404],
    422: errors[422],
  },
});

/* ───────────── Blocs ───────────── */

export const listProjectBlocsRoute = createRoute({
  operationId: 'listProjectBlocs',
  method: 'get',
  path: `${API_PREFIX}/projects/{id}/blocs`,
  tags: ['projects'],
  summary: 'Lister les blocs d’un projet (triés par position)',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(z.array(ProjectBlocSchema), 'Blocs'), 404: errors[404] },
});

export const createProjectBlocRoute = createRoute({
  operationId: 'createProjectBloc',
  method: 'post',
  path: `${API_PREFIX}/projects/{id}/blocs`,
  tags: ['projects'],
  summary: 'Créer un bloc',
  description:
    '`text` sans intégration, `demo` et `video` avec `integrationUrl`. `carousel` n’est pas encore pris en charge. ' +
    'Sans position, le bloc est ajouté à la fin.',
  request: { params: IdParamsSchema, body: jsonBody(ProjectBlocCreateSchema) },
  responses: {
    201: jsonContent(ProjectBlocSchema, 'Bloc créé'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const updateProjectBlocRoute = createRoute({
  operationId: 'updateProjectBloc',
  method: 'patch',
  path: `${API_PREFIX}/blocs/{id}`,
  tags: ['projects'],
  summary: 'Modifier un bloc',
  description: 'Seuls les blocs `demo` et `video` ont une intégration (422 sinon).',
  request: { params: IdParamsSchema, body: jsonBody(ProjectBlocUpdateSchema) },
  responses: {
    200: jsonContent(ProjectBlocSchema, 'Bloc modifié'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const upsertProjectBlocTranslationRoute = createRoute({
  operationId: 'upsertProjectBlocTranslation',
  method: 'put',
  path: `${API_PREFIX}/blocs/{id}/translations/{languageCode}`,
  tags: ['projects'],
  summary: 'Créer ou remplacer la traduction d’un bloc',
  request: { params: ProjectTranslationParamsSchema, body: jsonBody(ProjectBlocTranslationUpsertSchema) },
  responses: { 200: jsonContent(ProjectBlocSchema, 'Bloc à jour'), 400: errors[400], 404: errors[404] },
});

export const deleteProjectBlocTranslationRoute = createRoute({
  operationId: 'deleteProjectBlocTranslation',
  method: 'delete',
  path: `${API_PREFIX}/blocs/{id}/translations/{languageCode}`,
  tags: ['projects'],
  summary: 'Supprimer la traduction d’un bloc',
  description: 'Refusé (422) si c’est sa dernière traduction.',
  request: { params: ProjectTranslationParamsSchema },
  responses: { 200: jsonContent(ProjectBlocSchema, 'Bloc à jour'), 404: errors[404], 422: errors[422] },
});

export const moveProjectBlocRoute = createRoute({
  operationId: 'moveProjectBloc',
  method: 'post',
  path: `${API_PREFIX}/blocs/{id}/move`,
  tags: ['projects'],
  summary: 'Déplacer un bloc dans son projet',
  request: { params: IdParamsSchema, body: jsonBody(MoveSchema) },
  responses: { 200: jsonContent(ProjectBlocSchema, 'Bloc déplacé'), 400: errors[400], 404: errors[404] },
});

export const deleteProjectBlocRoute = createRoute({
  operationId: 'deleteProjectBloc',
  method: 'delete',
  path: `${API_PREFIX}/blocs/{id}`,
  tags: ['projects'],
  summary: 'Supprimer un bloc (les positions suivantes sont resserrées)',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});
