import {
  googleCallbackRoute,
  googleLoginRoute,
  googleTokenRoute,
  listSessionsRoute,
  logoutRoute,
  meRoute,
  refreshRoute,
  revokeSessionRoute,
} from '@dashboard/shared';
import { revokeSession } from '../../data/database/core/core.mutations.ts';
import { findSessionAccountName, listActiveSessions } from '../../data/database/core/core.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { AppError, notFound, unauthenticated } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import {
  clearSessionCookies,
  getRefreshCookie,
  setOAuthCookies,
  setSessionCookies,
  takeOAuthCookies,
} from './auth.cookies.ts';
import { toAuthSessionDto, toSessionDto, toTokensDto } from './auth.dto.ts';
import { assertOwner, refreshSession, startSession } from './auth.helpers.ts';

export const authRoutes = ({ db, config, google }: Deps) => {
  const auth = config.auth;

  return (
    createRouter()
      /* ───────────── Connexion web : redirection Google (PKCE) ───────────── */

      .openapi(googleLoginRoute, (c) => {
        const { url, state, codeVerifier } = google.startWebLogin();
        setOAuthCookies(c, auth, { state, codeVerifier });
        return c.redirect(url.toString(), 302);
      })

      .openapi(googleCallbackRoute, async (c) => {
        const { code, state } = c.req.valid('query');
        const expected = takeOAuthCookies(c, auth);
        if (!expected.state || !expected.codeVerifier || state !== expected.state) {
          throw new AppError(400, 'INVALID_OAUTH_STATE', 'Connexion expirée ou invalide, recommencer');
        }

        const identity = await google.exchangeCode(code, expected.codeVerifier);
        assertOwner(auth, identity);

        const tokens = await startSession(db, auth, {
          platform: 'web',
          deviceName: c.req.header('user-agent')?.slice(0, 255) ?? null,
          accountName: identity.name,
        });
        setSessionCookies(c, auth, tokens);
        return c.redirect(auth.successRedirect, 302);
      })

      /* ───────────── Connexion native : ID token obtenu par l'app ───────────── */

      .openapi(googleTokenRoute, async (c) => {
        const { idToken, platform, deviceName } = c.req.valid('json');
        const identity = await google.verifyIdToken(idToken);
        assertOwner(auth, identity);
        const tokens = await startSession(db, auth, {
          platform,
          deviceName: deviceName ?? null,
          accountName: identity.name,
        });
        return c.json(toTokensDto(tokens), 201);
      })

      /* ───────────── Session courante ───────────── */

      .openapi(refreshRoute, async (c) => {
        const fromBody = c.req.valid('json').refreshToken;
        const refreshToken = fromBody ?? getRefreshCookie(c);
        if (!refreshToken) throw unauthenticated('INVALID_REFRESH_TOKEN', 'Refresh token manquant');

        const tokens = await refreshSession(db, auth, refreshToken);
        if (fromBody) return c.json(toTokensDto(tokens), 200);

        setSessionCookies(c, auth, tokens);
        return c.json(toAuthSessionDto(tokens), 200);
      })

      .openapi(logoutRoute, async (c) => {
        await revokeSession(db, c.get('auth').sessionId);
        clearSessionCookies(c, auth);
        return c.body(null, 204);
      })

      .openapi(meRoute, async (c) => {
        const { email, sessionId } = c.get('auth');
        return c.json({ email, name: await findSessionAccountName(db, sessionId), sessionId }, 200);
      })

      /* ───────────── Appareils connectés ───────────── */

      .openapi(listSessionsRoute, async (c) => {
        const current = c.get('auth').sessionId;
        return c.json(
          (await listActiveSessions(db)).map((s) => toSessionDto(s, current)),
          200,
        );
      })

      .openapi(revokeSessionRoute, async (c) => {
        const { id } = c.req.valid('param');
        if (!(await revokeSession(db, id))) throw notFound('Session');
        if (id === c.get('auth').sessionId) clearSessionCookies(c, auth);
        return c.body(null, 204);
      })
  );
};
