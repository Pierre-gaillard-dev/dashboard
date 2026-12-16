import { AUTH_COOKIES, EXTERNAL_PREFIX, publicRoutes } from '@dashboard/shared';
import { getCookie } from 'hono/cookie';
import { defineMiddleware } from 'hono/handler';
import { isSessionActive } from '../../data/database/core/core.queries.ts';
import { verifyAccessToken } from '../../lib/auth/tokens.ts';
import type { Deps } from '../../lib/deps.ts';
import { unauthenticated } from '../../lib/errors.ts';
import type { AppEnv } from '../../lib/router.ts';

/** Routes publiques du contrat (`security: []`), identifiées par « MÉTHODE chemin ». */
const PUBLIC = new Set(publicRoutes.map((route) => `${route.method.toUpperCase()} ${route.path}`));

const bearerToken = (header: string | undefined) => {
  const match = header?.match(/^Bearer\s+(.+)$/i);
  return match?.[1];
};

/** Routes des projets externes : protégées par leur propre clé, pas par la session du propriétaire. */
const isExternal = (path: string) => path.startsWith(`${EXTERNAL_PREFIX}/`);

/**
 * Protège toutes les routes, sauf les routes publiques et externes du contrat.
 * Token : en-tête `Authorization: Bearer` (natif) ou cookie `access_token` (web).
 * La session est aussi vérifiée en base : une session révoquée est refusée immédiatement.
 */
export const requireAuth = ({ db, config }: Deps) =>
  defineMiddleware<AppEnv>(async (c, next) => {
    if (c.req.method === 'OPTIONS' || isExternal(c.req.path) || PUBLIC.has(`${c.req.method} ${c.req.path}`)) {
      await next();
      return;
    }

    const token = bearerToken(c.req.header('authorization')) ?? getCookie(c, AUTH_COOKIES.accessToken);
    if (!token) throw unauthenticated();

    const claims = await verifyAccessToken(config.auth.jwtSecret, token);
    if (!claims) throw unauthenticated('INVALID_ACCESS_TOKEN', 'Access token invalide ou expiré');
    if (!(await isSessionActive(db, claims.sessionId))) {
      throw unauthenticated('SESSION_REVOKED', 'Session révoquée ou expirée');
    }

    c.set('auth', claims);
    await next();
  });
