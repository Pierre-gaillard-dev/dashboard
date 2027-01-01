import { createRoute, z } from '@hono/zod-openapi';
import { API_PREFIX, IdParamsSchema, ProjectIdParamsSchema } from '../schemas/common.ts';
import {
  ATTACHMENT_RETENTION_HOURS,
  AttachmentSchema,
  AttachmentUploadSchema,
  LabelCreateSchema,
  LabelSchema,
  LabelUpdateSchema,
  StatusCreateSchema,
  StatusSchema,
  StatusUpdateSchema,
  TicketCreateSchema,
  TicketListQuerySchema,
  TicketMoveSchema,
  TicketSchema,
  TicketUpdateSchema,
} from '../schemas/tickets.ts';
import { errors, jsonBody, jsonContent, noContent } from './helpers.ts';

/* ───────────── Statuses ───────────── */

export const listStatusesRoute = createRoute({
  operationId: 'listStatuses',
  method: 'get',
  path: `${API_PREFIX}/statuses`,
  tags: ['tickets'],
  summary: 'Lister les statuts (colonnes), triés par position',
  responses: { 200: jsonContent(z.array(StatusSchema), 'Statuts') },
});

export const createStatusRoute = createRoute({
  operationId: 'createStatus',
  method: 'post',
  path: `${API_PREFIX}/statuses`,
  tags: ['tickets'],
  summary: 'Créer un statut',
  request: { body: jsonBody(StatusCreateSchema) },
  responses: { 201: jsonContent(StatusSchema, 'Statut créé'), 400: errors[400], 409: errors[409] },
});

export const updateStatusRoute = createRoute({
  operationId: 'updateStatus',
  method: 'patch',
  path: `${API_PREFIX}/statuses/{id}`,
  tags: ['tickets'],
  summary: 'Modifier un statut',
  request: { params: IdParamsSchema, body: jsonBody(StatusUpdateSchema) },
  responses: {
    200: jsonContent(StatusSchema, 'Statut modifié'),
    400: errors[400],
    404: errors[404],
    409: errors[409],
  },
});

export const deleteStatusRoute = createRoute({
  operationId: 'deleteStatus',
  method: 'delete',
  path: `${API_PREFIX}/statuses/{id}`,
  tags: ['tickets'],
  summary: 'Supprimer un statut',
  description: 'Refusé (409) si des tickets l’utilisent encore.',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404], 409: errors[409] },
});

/* ───────────── Labels ───────────── */

export const listLabelsRoute = createRoute({
  operationId: 'listLabels',
  method: 'get',
  path: `${API_PREFIX}/projects/{projectId}/labels`,
  tags: ['tickets'],
  summary: 'Lister les labels d’un projet',
  request: { params: ProjectIdParamsSchema },
  responses: { 200: jsonContent(z.array(LabelSchema), 'Labels'), 404: errors[404] },
});

export const createLabelRoute = createRoute({
  operationId: 'createLabel',
  method: 'post',
  path: `${API_PREFIX}/projects/{projectId}/labels`,
  tags: ['tickets'],
  summary: 'Créer un label dans un projet',
  request: { params: ProjectIdParamsSchema, body: jsonBody(LabelCreateSchema) },
  responses: {
    201: jsonContent(LabelSchema, 'Label créé'),
    400: errors[400],
    404: errors[404],
    409: errors[409],
  },
});

export const updateLabelRoute = createRoute({
  operationId: 'updateLabel',
  method: 'patch',
  path: `${API_PREFIX}/labels/{id}`,
  tags: ['tickets'],
  summary: 'Modifier un label',
  request: { params: IdParamsSchema, body: jsonBody(LabelUpdateSchema) },
  responses: {
    200: jsonContent(LabelSchema, 'Label modifié'),
    400: errors[400],
    404: errors[404],
    409: errors[409],
  },
});

export const deleteLabelRoute = createRoute({
  operationId: 'deleteLabel',
  method: 'delete',
  path: `${API_PREFIX}/labels/{id}`,
  tags: ['tickets'],
  summary: 'Supprimer un label (le retire des tickets)',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

/* ───────────── Tickets ───────────── */

export const listTicketsRoute = createRoute({
  operationId: 'listTickets',
  method: 'get',
  path: `${API_PREFIX}/projects/{projectId}/tickets`,
  tags: ['tickets'],
  summary: 'Lister les tickets d’un projet (liste à plat, arborescence via parentId)',
  request: { params: ProjectIdParamsSchema, query: TicketListQuerySchema },
  responses: { 200: jsonContent(z.array(TicketSchema), 'Tickets'), 404: errors[404] },
});

export const createTicketRoute = createRoute({
  operationId: 'createTicket',
  method: 'post',
  path: `${API_PREFIX}/projects/{projectId}/tickets`,
  tags: ['tickets'],
  summary: 'Créer un ticket',
  request: { params: ProjectIdParamsSchema, body: jsonBody(TicketCreateSchema) },
  responses: {
    201: jsonContent(TicketSchema, 'Ticket créé'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const getTicketRoute = createRoute({
  operationId: 'getTicket',
  method: 'get',
  path: `${API_PREFIX}/tickets/{id}`,
  tags: ['tickets'],
  summary: 'Lire un ticket',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(TicketSchema, 'Ticket'), 404: errors[404] },
});

export const updateTicketRoute = createRoute({
  operationId: 'updateTicket',
  method: 'patch',
  path: `${API_PREFIX}/tickets/{id}`,
  tags: ['tickets'],
  summary: 'Modifier un ticket (hors statut, parent et position : voir /move)',
  request: { params: IdParamsSchema, body: jsonBody(TicketUpdateSchema) },
  responses: {
    200: jsonContent(TicketSchema, 'Ticket modifié'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

export const deleteTicketRoute = createRoute({
  operationId: 'deleteTicket',
  method: 'delete',
  path: `${API_PREFIX}/tickets/{id}`,
  tags: ['tickets'],
  summary: 'Supprimer un ticket et tous ses sous-tickets',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

export const moveTicketRoute = createRoute({
  operationId: 'moveTicket',
  method: 'post',
  path: `${API_PREFIX}/tickets/{id}/move`,
  tags: ['tickets'],
  summary: 'Déplacer un ticket (statut, parent, position)',
  description:
    'Passage dans un statut in_progress : startDate remplie si vide. Passage en done : endDate = maintenant. ' +
    'Retour depuis done : endDate effacée. Un ticket ne peut pas devenir le descendant de lui-même.',
  request: { params: IdParamsSchema, body: jsonBody(TicketMoveSchema) },
  responses: {
    200: jsonContent(TicketSchema, 'Ticket déplacé'),
    400: errors[400],
    404: errors[404],
    422: errors[422],
  },
});

/* ───────────── Pièces jointes ───────────── */

export const listAttachmentsRoute = createRoute({
  operationId: 'listAttachments',
  method: 'get',
  path: `${API_PREFIX}/tickets/{id}/attachments`,
  tags: ['tickets'],
  summary: 'Lister les pièces jointes d’un ticket, de la plus ancienne à la plus récente',
  description: 'Sans les pièces jointes retirées.',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(z.array(AttachmentSchema), 'Pièces jointes'), 404: errors[404] },
});

export const createAttachmentRoute = createRoute({
  operationId: 'createAttachment',
  method: 'post',
  path: `${API_PREFIX}/tickets/{id}/attachments`,
  tags: ['tickets'],
  summary: 'Joindre un fichier à un ticket',
  description:
    'Un fichier par requête, de tout type. Trop lourd (`ATTACHMENT_MAX_BYTES`, 20 Mo par défaut) : ' +
    '413 `ATTACHMENT_TOO_LARGE`. Vide : 422 `EMPTY_ATTACHMENT`. Autre corps que `multipart/form-data` : 415.',
  request: {
    params: IdParamsSchema,
    body: { content: { 'multipart/form-data': { schema: AttachmentUploadSchema } }, required: true },
  },
  responses: {
    201: jsonContent(AttachmentSchema, 'Pièce jointe créée'),
    400: errors[400],
    404: errors[404],
    413: errors[413],
    415: errors[415],
    422: errors[422],
  },
});

export const getAttachmentContentRoute = createRoute({
  operationId: 'getAttachmentContent',
  method: 'get',
  path: `${API_PREFIX}/attachments/{id}/content`,
  tags: ['tickets'],
  summary: 'Lire le fichier d’une pièce jointe',
  description:
    'Le corps est le fichier, avec son type dans `Content-Type` et son nom dans `Content-Disposition`. ' +
    'Il est toujours servi comme un téléchargement (`attachment`, `nosniff`).',
  request: { params: IdParamsSchema },
  responses: {
    200: {
      content: { 'application/octet-stream': { schema: z.string().openapi({ format: 'binary' }) } },
      description: 'Le fichier',
    },
    404: errors[404],
  },
});

export const deleteAttachmentRoute = createRoute({
  operationId: 'deleteAttachment',
  method: 'delete',
  path: `${API_PREFIX}/attachments/{id}`,
  tags: ['tickets'],
  summary: 'Retirer une pièce jointe',
  description:
    `Elle disparaît du ticket mais reste récupérable ${String(ATTACHMENT_RETENTION_HOURS)} heures ` +
    '(`/restore`). Passé ce délai, l’API efface son fichier.',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 404: errors[404] },
});

export const restoreAttachmentRoute = createRoute({
  operationId: 'restoreAttachment',
  method: 'post',
  path: `${API_PREFIX}/attachments/{id}/restore`,
  tags: ['tickets'],
  summary: 'Remettre une pièce jointe retirée',
  description: '404 si elle n’est pas retirée, ou si son délai est passé.',
  request: { params: IdParamsSchema },
  responses: { 200: jsonContent(AttachmentSchema, 'Pièce jointe remise'), 404: errors[404] },
});
