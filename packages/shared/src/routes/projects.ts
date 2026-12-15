import { createRoute, z } from '@hono/zod-openapi';
import { API_PREFIX, IdParamsSchema } from '../schemas/common.ts';
import {
  ProjectCreateSchema,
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
  method: 'get',
  path: `${API_PREFIX}/stacks`,
  tags: ['projects'],
  summary: 'Lister les stacks',
  responses: { 200: jsonContent(z.array(StackSchema), 'Stacks') },
});

export const createStackRoute = createRoute({
  method: 'post',
  path: `${API_PREFIX}/stacks`,
  tags: ['projects'],
  summary: 'Créer une stack',
  request: { body: jsonBody(StackCreateSchema) },
  responses: { 201: jsonContent(StackSchema, 'Stack créée'), 400: errors[400], 409: errors[409] },
});

export const updateStackRoute = createRoute({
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
  method: 'delete',
  path: `${API_PREFIX}/stacks/{id}`,
  tags: ['projects'],
  summary: 'Supprimer une stack (la retire des projets)',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

/* ───────────── Projects ───────────── */

export const listProjectsRoute = createRoute({
  method: 'get',
  path: `${API_PREFIX}/projects`,
  tags: ['projects'],
  summary: 'Lister les projets (triés par position)',
  responses: { 200: jsonContent(z.array(ProjectSchema), 'Projets') },
});

export const getProjectRoute = createRoute({
  method: 'get',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Lire un projet',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(ProjectSchema, 'Projet'), 404: errors[404] },
});

export const createProjectRoute = createRoute({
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
  method: 'patch',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Modifier un projet',
  description: 'Publier (isPublic = true) exige metaTitle et metaDescription dans toutes les traductions.',
  request: { params: IdParamsSchema, body: jsonBody(ProjectUpdateSchema) },
  responses: {
    200: jsonContent(ProjectSchema, 'Projet modifié'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const deleteProjectRoute = createRoute({
  method: 'delete',
  path: `${API_PREFIX}/projects/{id}`,
  tags: ['projects'],
  summary: 'Supprimer un projet',
  description: 'Refusé (409) si le projet a encore des tickets ou des labels.',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404], 409: errors[409] },
});

export const upsertProjectTranslationRoute = createRoute({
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
