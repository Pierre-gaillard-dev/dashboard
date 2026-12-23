import { createRoute, z } from '@hono/zod-openapi';
import {
  AuthTokensSchema,
  GoogleCallbackQuerySchema,
  GoogleTokenExchangeSchema,
  MeSchema,
  RefreshRequestSchema,
  RefreshResponseSchema,
  SessionSchema,
} from '../schemas/auth.ts';
import { API_PREFIX, ErrorSchema, IdParamsSchema } from '../schemas/common.ts';
import { errors, jsonBody, jsonContent, noContent } from './helpers.ts';

const unauthorized = jsonContent(ErrorSchema, 'Non authentifié ou session invalide');
const forbidden = jsonContent(ErrorSchema, 'Compte Google non autorisé');

/* ───────────── Routes publiques (security: []) ───────────── */

export const googleLoginRoute = createRoute({
  operationId: 'googleLogin',
  method: 'get',
  path: `${API_PREFIX}/auth/google/login`,
  tags: ['auth'],
  summary: 'Web : démarrer la connexion Google',
  description: 'Redirige vers Google (PKCE). Le state et le code verifier sont gardés en cookies HttpOnly.',
  security: [],
  responses: { 302: { description: 'Redirection vers Google' } },
});

export const googleCallbackRoute = createRoute({
  operationId: 'googleCallback',
  method: 'get',
  path: `${API_PREFIX}/auth/google/callback`,
  tags: ['auth'],
  summary: 'Web : retour de Google',
  description:
    'Vérifie le state, échange le code, contrôle l’email (whitelist), crée la session, ' +
    'pose les cookies access_token / refresh_token puis redirige vers l’app web.',
  security: [],
  request: { query: GoogleCallbackQuerySchema },
  responses: {
    302: { description: 'Connecté : redirection vers l’app web' },
    400: errors[400],
    403: forbidden,
  },
});

export const googleTokenRoute = createRoute({
  operationId: 'googleToken',
  method: 'post',
  path: `${API_PREFIX}/auth/google/token`,
  tags: ['auth'],
  summary: 'Natif : échanger un ID token Google contre une session',
  security: [],
  request: { body: jsonBody(GoogleTokenExchangeSchema) },
  responses: {
    201: jsonContent(AuthTokensSchema, 'Session créée'),
    400: errors[400],
    401: unauthorized,
    403: forbidden,
  },
});

export const refreshRoute = createRoute({
  operationId: 'refresh',
  method: 'post',
  path: `${API_PREFIX}/auth/refresh`,
  tags: ['auth'],
  summary: 'Renouveler l’access token (rotation du refresh token)',
  description:
    'Natif : refreshToken dans le corps, tokens renvoyés dans le corps. ' +
    'Web : refresh token lu dans le cookie, nouveaux tokens posés en cookies.',
  security: [],
  request: { body: { ...jsonBody(RefreshRequestSchema), required: false } },
  responses: { 200: jsonContent(RefreshResponseSchema, 'Tokens renouvelés'), 401: unauthorized },
});

/* ───────────── Routes protégées ───────────── */

export const logoutRoute = createRoute({
  operationId: 'logout',
  method: 'post',
  path: `${API_PREFIX}/auth/logout`,
  tags: ['auth'],
  summary: 'Se déconnecter (révoque la session courante)',
  responses: { 204: noContent, 401: unauthorized },
});

export const meRoute = createRoute({
  operationId: 'getMe',
  method: 'get',
  path: `${API_PREFIX}/auth/me`,
  tags: ['auth'],
  summary: 'Utilisateur et session courants',
  responses: { 200: jsonContent(MeSchema, 'Utilisateur connecté'), 401: unauthorized },
});

export const listSessionsRoute = createRoute({
  operationId: 'listSessions',
  method: 'get',
  path: `${API_PREFIX}/auth/sessions`,
  tags: ['auth'],
  summary: 'Lister les sessions actives (appareils connectés)',
  responses: { 200: jsonContent(z.array(SessionSchema), 'Sessions actives'), 401: unauthorized },
});

export const revokeSessionRoute = createRoute({
  operationId: 'revokeSession',
  method: 'delete',
  path: `${API_PREFIX}/auth/sessions/{id}`,
  tags: ['auth'],
  summary: 'Révoquer une session (ex. appareil perdu)',
  request: { params: IdParamsSchema },
  responses: { 204: noContent, 401: unauthorized, 404: errors[404] },
});
