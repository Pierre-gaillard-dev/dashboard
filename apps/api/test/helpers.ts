import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { sql } from 'drizzle-orm';
import { afterAll, beforeEach, inject } from 'vitest';
import { createApp } from '../src/app.ts';
import type { Config } from '../src/config.ts';
import { createDatabase } from '../src/data/database/client.ts';
import { startSession } from '../src/features/auth/auth.helpers.ts';
import type { GoogleAuth, GoogleIdentity } from '../src/lib/auth/google.ts';
import { AppError } from '../src/lib/errors.ts';
import { createLogger } from '../src/lib/logger.ts';

export const OWNER_EMAIL = 'owner@example.com';
export const PORTFOLIO_API_KEY = 'portfolio-key-portfolio-key-portfolio-key';

/** Faux Google : `identity` est l'identité renvoyée pour un code ou un ID token valide. */
export const createFakeGoogle = () => {
  const fake = {
    identity: { email: OWNER_EMAIL, emailVerified: true, name: 'Ada' } as GoogleIdentity,
    validCode: 'valid-code',
    validIdToken: 'valid-id-token',
  };
  const google: GoogleAuth = {
    startWebLogin: () => ({
      url: new URL('https://accounts.google.com/o/oauth2/v2/auth?state=state-123'),
      state: 'state-123',
      codeVerifier: 'verifier-123',
    }),
    exchangeCode: (code, verifier) => {
      if (code !== fake.validCode || verifier !== 'verifier-123') {
        return Promise.reject(new AppError(400, 'GOOGLE_EXCHANGE_FAILED', 'code invalide'));
      }
      return Promise.resolve(fake.identity);
    },
    verifyIdToken: (idToken) => {
      if (idToken !== fake.validIdToken) {
        return Promise.reject(new AppError(401, 'INVALID_GOOGLE_TOKEN', 'token invalide'));
      }
      return Promise.resolve(fake.identity);
    },
  };
  return { fake, google };
};

export interface RequestOptions {
  /** Envoie l'access token de la session de test (par défaut : oui). */
  auth?: boolean;
  headers?: Record<string, string>;
}

/**
 * App branchée sur la base de test. Avant chaque test : tables vidées, statuts par défaut recréés,
 * et une session propriétaire ouverte (son access token est envoyé par défaut).
 */
export const setupTestApp = () => {
  const config: Config = {
    env: 'test',
    port: 0,
    logLevel: 'silent',
    databaseUrl: inject('databaseUrl'),
    defaultLanguage: 'fr',
    apiDocsEnabled: true,
    auth: {
      ownerEmail: OWNER_EMAIL,
      jwtSecret: 'test-secret-test-secret-test-secret-0123',
      accessTokenTtlSeconds: 900,
      refreshTokenTtlDays: 30,
      successRedirect: '/apres-connexion',
      cookieSecure: false,
      googleWeb: null,
      googleAudiences: ['test-client-id'],
    },
    external: { portfolioApiKey: PORTFOLIO_API_KEY },
    // Un dossier à part pour chaque fichier de tests, et une limite basse pour la dépasser sans peine.
    attachments: { dir: mkdtempSync(join(tmpdir(), 'dashboard-pieces-jointes-')), maxBytes: 4096 },
  };
  const { db, close } = createDatabase(config.databaseUrl);
  const { fake, google } = createFakeGoogle();
  const app = createApp({ config, db, logger: createLogger(config), google });
  const session = { accessToken: '', refreshToken: '', sessionId: '' };

  beforeEach(async () => {
    await db.execute(sql`
      TRUNCATE ticket_label, ticket_attachment, ticket, label, status,
               project_stack, tx_project_bloc, project_bloc, tx_project, project, stack,
               diagram, session
      RESTART IDENTITY CASCADE
    `);
    await db.execute(sql`
      INSERT INTO status (slug, name, category, position, color) VALUES
        ('todo', 'À faire', 'todo', 0, '#94a3b8'),
        ('in-progress', 'En cours', 'in_progress', 1, '#3b82f6'),
        ('done', 'Terminé', 'done', 2, '#22c55e')
    `);
    fake.identity = { email: OWNER_EMAIL, emailVerified: true, name: 'Ada' };
    Object.assign(
      session,
      await startSession(db, config.auth, { platform: 'android', deviceName: 'test', accountName: null }),
    );
  });

  afterAll(async () => {
    await close();
    rmSync(config.attachments.dir, { recursive: true, force: true });
  });

  /** Requête JSON sur l'app ; renvoie le statut, le corps décodé et la réponse brute. */
  const request = async <T = unknown>(
    method: string,
    path: string,
    body?: unknown,
    options: RequestOptions = {},
  ) => {
    const headers: Record<string, string> = { ...options.headers };
    if (options.auth !== false) headers.authorization = `Bearer ${session.accessToken}`;
    if (body !== undefined) headers['content-type'] = 'application/json';
    const res = await app.request(path, {
      method,
      headers,
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
    });
    const text = await res.text();
    const isJson = res.headers.get('content-type')?.includes('application/json') === true;
    return { status: res.status, body: (isJson && text ? JSON.parse(text) : null) as T, res };
  };

  return { app, db, config, fake, session, request };
};
