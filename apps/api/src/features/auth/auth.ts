import {
  AUTH_COOKIES,
  googleCallbackRoute,
  googleLoginRoute,
  googleTokenRoute,
  listSessionsRoute,
  logoutRoute,
  meRoute,
  refreshRoute,
  revokeSessionRoute,
  type Session,
} from '@dashboard/shared';
import type { Context } from 'hono';
import { deleteCookie, getCookie, setCookie } from 'hono/cookie';
import type { CookieOptions } from 'hono/utils/cookie';
import type { AuthConfig } from '../../config.ts';
import { listActiveSessions, revokeSession, type SessionRow } from '../../data/database/core/sessions.ts';
import type { Deps } from '../../lib/deps.ts';
import { AppError, notFound, unauthenticated } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { assertOwner, type IssuedTokens, refreshSession, startSession } from './sessions.ts';

/* ───────────── Cookies ───────────── */

const OAUTH_COOKIES = { state: 'oauth_state', codeVerifier: 'oauth_code_verifier' } as const;
const OAUTH_COOKIE_PATH = '/v1/auth/google';
/** Le refresh token n'est envoyé qu'aux routes d'auth. */
const REFRESH_COOKIE_PATH = '/v1/auth';

const baseCookie = (auth: AuthConfig): CookieOptions => ({ httpOnly: true, secure: auth.cookieSecure });

const setSessionCookies = (c: Context, auth: AuthConfig, tokens: IssuedTokens) => {
  // Strict : jamais envoyés depuis un autre site (protection CSRF).
  setCookie(c, AUTH_COOKIES.accessToken, tokens.accessToken, {
    ...baseCookie(auth),
    sameSite: 'Strict',
    path: '/',
    expires: tokens.accessTokenExpiresAt,
  });
  setCookie(c, AUTH_COOKIES.refreshToken, tokens.refreshToken, {
    ...baseCookie(auth),
    sameSite: 'Strict',
    path: REFRESH_COOKIE_PATH,
    expires: tokens.refreshTokenExpiresAt,
  });
};

const clearSessionCookies = (c: Context, auth: AuthConfig) => {
  deleteCookie(c, AUTH_COOKIES.accessToken, { ...baseCookie(auth), path: '/' });
  deleteCookie(c, AUTH_COOKIES.refreshToken, { ...baseCookie(auth), path: REFRESH_COOKIE_PATH });
};

/* ───────────── DTO ───────────── */

const toTokensDto = (t: IssuedTokens) => ({
  sessionId: t.sessionId,
  accessToken: t.accessToken,
  accessTokenExpiresAt: t.accessTokenExpiresAt.toISOString(),
  refreshToken: t.refreshToken,
  refreshTokenExpiresAt: t.refreshTokenExpiresAt.toISOString(),
});

const toSessionDto = (s: SessionRow, currentId: string): Session => ({
  id: s.id,
  platform: s.platform,
  deviceName: s.deviceName,
  createdAt: s.createdAt.toISOString(),
  lastUsedAt: s.lastUsedAt?.toISOString() ?? null,
  expiresAt: s.expiresAt.toISOString(),
  current: s.id === currentId,
});

/* ───────────── Routes ───────────── */

export const authRoutes = ({ db, config, google }: Deps) => {
  const auth = config.auth;

  return (
    createRouter()
      /* Web : redirection Google (PKCE), state et verifier gardés en cookies le temps du aller-retour. */
      .openapi(googleLoginRoute, (c) => {
        const { url, state, codeVerifier } = google.startWebLogin();
        // Lax : les cookies doivent revenir sur la redirection depuis Google (navigation de premier niveau).
        const oauthCookie: CookieOptions = {
          ...baseCookie(auth),
          sameSite: 'Lax',
          path: OAUTH_COOKIE_PATH,
          maxAge: 600,
        };
        setCookie(c, OAUTH_COOKIES.state, state, oauthCookie);
        setCookie(c, OAUTH_COOKIES.codeVerifier, codeVerifier, oauthCookie);
        return c.redirect(url.toString(), 302);
      })

      .openapi(googleCallbackRoute, async (c) => {
        const { code, state } = c.req.valid('query');
        const expectedState = getCookie(c, OAUTH_COOKIES.state);
        const codeVerifier = getCookie(c, OAUTH_COOKIES.codeVerifier);
        deleteCookie(c, OAUTH_COOKIES.state, { ...baseCookie(auth), path: OAUTH_COOKIE_PATH });
        deleteCookie(c, OAUTH_COOKIES.codeVerifier, { ...baseCookie(auth), path: OAUTH_COOKIE_PATH });

        if (!expectedState || !codeVerifier || state !== expectedState) {
          throw new AppError(400, 'INVALID_OAUTH_STATE', 'Connexion expirée ou invalide, recommencer');
        }

        const identity = await google.exchangeCode(code, codeVerifier);
        assertOwner(auth, identity);

        const tokens = await startSession(db, auth, {
          platform: 'web',
          deviceName: c.req.header('user-agent')?.slice(0, 255) ?? null,
        });
        setSessionCookies(c, auth, tokens);
        return c.redirect(auth.successRedirect, 302);
      })

      /* Natif : ID token obtenu par l'app (Credential Manager Android, navigateur système + PKCE sur Ubuntu). */
      .openapi(googleTokenRoute, async (c) => {
        const { idToken, platform, deviceName } = c.req.valid('json');
        const identity = await google.verifyIdToken(idToken);
        assertOwner(auth, identity);
        const tokens = await startSession(db, auth, { platform, deviceName: deviceName ?? null });
        return c.json(toTokensDto(tokens), 201);
      })

      .openapi(refreshRoute, async (c) => {
        const body = c.req.valid('json');
        const fromBody = body.refreshToken;
        const refreshToken = fromBody ?? getCookie(c, AUTH_COOKIES.refreshToken);
        if (!refreshToken) throw unauthenticated('INVALID_REFRESH_TOKEN', 'Refresh token manquant');

        const tokens = await refreshSession(db, auth, refreshToken);
        if (fromBody) return c.json(toTokensDto(tokens), 200);

        setSessionCookies(c, auth, tokens);
        return c.json(
          {
            sessionId: tokens.sessionId,
            accessTokenExpiresAt: tokens.accessTokenExpiresAt.toISOString(),
            refreshTokenExpiresAt: tokens.refreshTokenExpiresAt.toISOString(),
          },
          200,
        );
      })

      .openapi(logoutRoute, async (c) => {
        await revokeSession(db, c.get('auth').sessionId);
        clearSessionCookies(c, auth);
        return c.body(null, 204);
      })

      .openapi(meRoute, (c) => {
        const { email, sessionId } = c.get('auth');
        return c.json({ email, sessionId }, 200);
      })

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
