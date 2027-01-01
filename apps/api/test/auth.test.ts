import type { ApiError, AuthSession, AuthTokens, Me, Session } from '@dashboard/shared';
import { describe, expect, it } from 'vitest';
import { setupTestApp } from './helpers.ts';

const { request, fake, session, app } = setupTestApp();

/** Extrait les cookies posés par une réponse : nom → valeur (et attributs bruts). */
const cookiesOf = (res: Response) =>
  Object.fromEntries(
    res.headers.getSetCookie().map((raw) => {
      const [pair = ''] = raw.split(';');
      const [name = '', value = ''] = pair.split('=');
      return [name, { value, raw }];
    }),
  );

describe('protection des routes', () => {
  it('refuse une route /v1 sans token (401)', async () => {
    const { status, body } = await request<ApiError>('GET', '/v1/projects', undefined, { auth: false });
    expect(status).toBe(401);
    expect(body.error.code).toBe('UNAUTHENTICATED');
  });

  it('refuse un token invalide', async () => {
    const { status, body } = await request<ApiError>('GET', '/v1/projects', undefined, {
      auth: false,
      headers: { authorization: 'Bearer pas-un-jwt' },
    });
    expect(status).toBe(401);
    expect(body.error.code).toBe('INVALID_ACCESS_TOKEN');
  });

  it('laisse passer les routes publiques et la documentation', async () => {
    expect((await request('GET', '/health', undefined, { auth: false })).status).toBe(200);
    expect((await request('GET', '/openapi.json', undefined, { auth: false })).status).toBe(200);
  });

  it('accepte le cookie access_token (web)', async () => {
    const res = await app.request('/v1/auth/me', {
      headers: { cookie: `access_token=${session.accessToken}` },
    });
    expect(res.status).toBe(200);
  });

  it('GET /v1/auth/me', async () => {
    const { body } = await request<Me>('GET', '/v1/auth/me');
    // Une session ouverte sans nom Google n'en donne pas.
    expect(body).toEqual({ email: 'owner@example.com', name: null, sessionId: session.sessionId });
  });
});

describe('connexion native (ID token Google)', () => {
  it('ouvre une session et renvoie les tokens', async () => {
    const { status, body } = await request<AuthTokens>(
      'POST',
      '/v1/auth/google/token',
      { idToken: fake.validIdToken, platform: 'ubuntu', deviceName: 'PC fixe' },
      { auth: false },
    );
    expect(status).toBe(201);
    expect(body.accessToken).toBeTruthy();
    expect(body.refreshToken).toBeTruthy();

    const me = await request<Me>('GET', '/v1/auth/me', undefined, {
      auth: false,
      headers: { authorization: `Bearer ${body.accessToken}` },
    });
    expect(me.body.sessionId).toBe(body.sessionId);
    // Le nom du compte Google est gardé avec la session.
    expect(me.body.name).toBe('Ada');
  });

  it('refuse un autre compte Google (whitelist)', async () => {
    fake.identity = { email: 'intrus@example.com', emailVerified: true, name: null };
    const { status, body } = await request<ApiError>(
      'POST',
      '/v1/auth/google/token',
      { idToken: fake.validIdToken, platform: 'android' },
      { auth: false },
    );
    expect(status).toBe(403);
    expect(body.error.code).toBe('ACCOUNT_NOT_ALLOWED');
  });

  it('refuse un email non vérifié', async () => {
    fake.identity = { email: 'owner@example.com', emailVerified: false, name: null };
    const { status } = await request(
      'POST',
      '/v1/auth/google/token',
      { idToken: fake.validIdToken, platform: 'android' },
      { auth: false },
    );
    expect(status).toBe(403);
  });

  it('refuse un ID token invalide', async () => {
    const { status } = await request(
      'POST',
      '/v1/auth/google/token',
      { idToken: 'faux', platform: 'android' },
      { auth: false },
    );
    expect(status).toBe(401);
  });
});

describe('refresh token', () => {
  it('rotation : nouveaux tokens, l’ancien refresh token ne marche plus', async () => {
    const first = await request<AuthTokens>(
      'POST',
      '/v1/auth/refresh',
      { refreshToken: session.refreshToken },
      { auth: false },
    );
    expect(first.status).toBe(200);
    expect(first.body.refreshToken).not.toBe(session.refreshToken);
    expect(first.body.sessionId).toBe(session.sessionId);

    const reused = await request<ApiError>(
      'POST',
      '/v1/auth/refresh',
      { refreshToken: session.refreshToken },
      { auth: false },
    );
    expect(reused.status).toBe(401);
    expect(reused.body.error.code).toBe('INVALID_REFRESH_TOKEN');
  });

  it('web : lit le cookie et repose les cookies', async () => {
    const res = await app.request('/v1/auth/refresh', {
      method: 'POST',
      headers: { cookie: `refresh_token=${session.refreshToken}` },
    });
    expect(res.status).toBe(200);
    const body = (await res.json()) as AuthSession;
    expect(body).not.toHaveProperty('refreshToken');
    const cookies = cookiesOf(res);
    expect(cookies.access_token?.raw).toMatch(/HttpOnly/);
    expect(cookies.access_token?.raw).toMatch(/SameSite=Strict/);
    expect(cookies.refresh_token?.raw).toMatch(/Path=\/v1\/auth/);
  });
});

describe('sessions', () => {
  it('liste les sessions et révoque immédiatement un appareil', async () => {
    const other = await request<AuthTokens>(
      'POST',
      '/v1/auth/google/token',
      { idToken: fake.validIdToken, platform: 'ubuntu' },
      { auth: false },
    );

    const list = await request<Session[]>('GET', '/v1/auth/sessions');
    expect(list.body).toHaveLength(2);
    expect(list.body.find((s) => s.current)?.id).toBe(session.sessionId);

    expect((await request('DELETE', `/v1/auth/sessions/${other.body.sessionId}`)).status).toBe(204);

    // L'access token de la session révoquée est refusé tout de suite.
    const revoked = await request<ApiError>('GET', '/v1/auth/me', undefined, {
      auth: false,
      headers: { authorization: `Bearer ${other.body.accessToken}` },
    });
    expect(revoked.status).toBe(401);
    expect(revoked.body.error.code).toBe('SESSION_REVOKED');

    expect((await request('DELETE', `/v1/auth/sessions/${other.body.sessionId}`)).status).toBe(404);
  });

  it('logout révoque la session courante', async () => {
    expect((await request('POST', '/v1/auth/logout')).status).toBe(204);
    expect((await request('GET', '/v1/auth/me')).status).toBe(401);
  });
});

describe('connexion web (redirection Google)', () => {
  it('login redirige vers Google et pose state + verifier', async () => {
    const res = await app.request('/v1/auth/google/login');
    expect(res.status).toBe(302);
    expect(res.headers.get('location')).toContain('accounts.google.com');
    const cookies = cookiesOf(res);
    expect(cookies.oauth_state?.value).toBe('state-123');
    expect(cookies.oauth_code_verifier?.raw).toMatch(/SameSite=Lax/);
  });

  it('callback : crée la session web, pose les cookies et redirige', async () => {
    const res = await app.request(`/v1/auth/google/callback?code=${fake.validCode}&state=state-123`, {
      headers: { cookie: 'oauth_state=state-123; oauth_code_verifier=verifier-123' },
    });
    expect(res.status).toBe(302);
    expect(res.headers.get('location')).toBe('/apres-connexion');
    const cookies = cookiesOf(res);
    expect(cookies.access_token?.value).toBeTruthy();
    expect(cookies.refresh_token?.value).toBeTruthy();

    const list = await request<Session[]>('GET', '/v1/auth/sessions');
    expect(list.body.map((s) => s.platform).sort()).toEqual(['android', 'web']);
  });

  it('callback : refuse un state qui ne correspond pas', async () => {
    const res = await app.request(`/v1/auth/google/callback?code=${fake.validCode}&state=autre`, {
      headers: { cookie: 'oauth_state=state-123; oauth_code_verifier=verifier-123' },
    });
    expect(res.status).toBe(400);
    expect(((await res.json()) as ApiError).error.code).toBe('INVALID_OAUTH_STATE');
  });

  it('callback : refuse un compte non autorisé', async () => {
    fake.identity = { email: 'intrus@example.com', emailVerified: true, name: null };
    const res = await app.request(`/v1/auth/google/callback?code=${fake.validCode}&state=state-123`, {
      headers: { cookie: 'oauth_state=state-123; oauth_code_verifier=verifier-123' },
    });
    expect(res.status).toBe(403);
  });
});
