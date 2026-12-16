import { AUTH_COOKIES } from '@dashboard/shared';
import type { Context } from 'hono';
import { deleteCookie, getCookie, setCookie } from 'hono/cookie';
import type { CookieOptions } from 'hono/utils/cookie';
import type { AuthConfig } from '../../config.ts';
import type { IssuedTokens } from './auth.helpers.ts';

const OAUTH_COOKIES = { state: 'oauth_state', codeVerifier: 'oauth_code_verifier' } as const;
const OAUTH_COOKIE_PATH = '/v1/auth/google';
/** Le refresh token n'est envoyé qu'aux routes d'auth. */
const REFRESH_COOKIE_PATH = '/v1/auth';

const baseCookie = (auth: AuthConfig): CookieOptions => ({ httpOnly: true, secure: auth.cookieSecure });

/* ───────────── Session ───────────── */

export const setSessionCookies = (c: Context, auth: AuthConfig, tokens: IssuedTokens) => {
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

export const clearSessionCookies = (c: Context, auth: AuthConfig) => {
  deleteCookie(c, AUTH_COOKIES.accessToken, { ...baseCookie(auth), path: '/' });
  deleteCookie(c, AUTH_COOKIES.refreshToken, { ...baseCookie(auth), path: REFRESH_COOKIE_PATH });
};

export const getRefreshCookie = (c: Context) => getCookie(c, AUTH_COOKIES.refreshToken);

/* ───────────── OAuth web (aller-retour Google) ───────────── */

export const setOAuthCookies = (
  c: Context,
  auth: AuthConfig,
  values: { state: string; codeVerifier: string },
) => {
  // Lax : les cookies doivent revenir sur la redirection depuis Google (navigation de premier niveau).
  const options: CookieOptions = {
    ...baseCookie(auth),
    sameSite: 'Lax',
    path: OAUTH_COOKIE_PATH,
    maxAge: 600,
  };
  setCookie(c, OAUTH_COOKIES.state, values.state, options);
  setCookie(c, OAUTH_COOKIES.codeVerifier, values.codeVerifier, options);
};

/** Lit puis efface les cookies OAuth : ils ne servent qu'une fois. */
export const takeOAuthCookies = (c: Context, auth: AuthConfig) => {
  const state = getCookie(c, OAUTH_COOKIES.state);
  const codeVerifier = getCookie(c, OAUTH_COOKIES.codeVerifier);
  deleteCookie(c, OAUTH_COOKIES.state, { ...baseCookie(auth), path: OAUTH_COOKIE_PATH });
  deleteCookie(c, OAUTH_COOKIES.codeVerifier, { ...baseCookie(auth), path: OAUTH_COOKIE_PATH });
  return { state, codeVerifier };
};
