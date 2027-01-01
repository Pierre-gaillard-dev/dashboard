import { describe, expect, it } from 'vitest';
import { loadConfig } from '../src/config.ts';
import { nextStatusDates } from '../src/features/tickets/tickets.helpers.ts';
import {
  generateRefreshToken,
  hashToken,
  signAccessToken,
  verifyAccessToken,
} from '../src/lib/auth/tokens.ts';
import { toIdentity } from '../src/lib/auth/google.ts';
import { slugify } from '../src/lib/slug.ts';

describe('slugify', () => {
  it('normalise accents, casse et ponctuation', () => {
    expect(slugify('Mon Projet Été !')).toBe('mon-projet-ete');
    expect(slugify('  Dashboard -- Overkill  ')).toBe('dashboard-overkill');
  });

  it('renvoie une valeur par défaut si rien ne reste', () => {
    expect(slugify('!!!')).toBe('sans-titre');
  });
});

describe('toIdentity', () => {
  const claims = { email: 'Ada@Example.com', email_verified: true };

  it('garde le prénom, à défaut le nom complet', () => {
    expect(toIdentity({ ...claims, given_name: ' Ada ', name: 'Ada Lovelace' })).toEqual({
      email: 'ada@example.com',
      emailVerified: true,
      name: 'Ada',
    });
    expect(toIdentity({ ...claims, name: 'Ada Lovelace' }).name).toBe('Ada Lovelace');
  });

  it('n’invente pas de nom sans le scope profile', () => {
    expect(toIdentity(claims).name).toBeNull();
    expect(toIdentity({ ...claims, given_name: '  ' }).name).toBeNull();
  });

  it('coupe un nom plus long que sa colonne', () => {
    expect(toIdentity({ ...claims, name: 'a'.repeat(300) }).name).toHaveLength(255);
  });
});

describe('nextStatusDates', () => {
  const now = new Date('2026-12-15T10:00:00Z');
  const before = new Date('2026-12-01T10:00:00Z');
  const empty = { startDate: null, endDate: null };

  it('remplit startDate au premier passage en in_progress', () => {
    expect(nextStatusDates('todo', 'in_progress', empty, now)).toEqual({ startDate: now, endDate: null });
  });

  it('ne remplace pas une startDate existante', () => {
    expect(nextStatusDates('todo', 'in_progress', { startDate: before, endDate: null }, now).startDate).toBe(
      before,
    );
  });

  it('remplit endDate au passage en done', () => {
    expect(nextStatusDates('in_progress', 'done', { startDate: before, endDate: null }, now)).toEqual({
      startDate: before,
      endDate: now,
    });
  });

  it('garde endDate entre deux statuts done', () => {
    expect(nextStatusDates('done', 'done', { startDate: null, endDate: before }, now).endDate).toBe(before);
  });

  it('efface endDate quand le ticket revient en arrière', () => {
    expect(nextStatusDates('done', 'todo', { startDate: before, endDate: before }, now)).toEqual({
      startDate: before,
      endDate: null,
    });
  });

  it('applique les règles à la création (from = null)', () => {
    expect(nextStatusDates(null, 'done', empty, now)).toEqual({ startDate: null, endDate: now });
  });
});

describe('access token (JWT)', () => {
  const secret = 'unit-secret-unit-secret-unit-secret-0123';
  const claims = { sessionId: '7f1c2d3e-0000-4000-8000-000000000001', email: 'owner@example.com' };

  it('signe puis vérifie', async () => {
    const { token } = await signAccessToken(secret, claims, 900);
    expect(await verifyAccessToken(secret, token)).toEqual(claims);
  });

  it('refuse un token expiré', async () => {
    const { token } = await signAccessToken(secret, claims, 60, new Date(Date.now() - 3_600_000));
    expect(await verifyAccessToken(secret, token)).toBeNull();
  });

  it('refuse un token signé avec un autre secret', async () => {
    const { token } = await signAccessToken('autre-secret-autre-secret-autre-secret', claims, 900);
    expect(await verifyAccessToken(secret, token)).toBeNull();
  });

  it('hash de refresh token stable et différent du token', () => {
    const token = generateRefreshToken();
    expect(hashToken(token)).toBe(hashToken(token));
    expect(hashToken(token)).not.toContain(token);
  });
});

describe('loadConfig', () => {
  const base = {
    DATABASE_URL: 'postgres://u:p@localhost:5432/db',
    OWNER_EMAIL: 'Owner@Example.com',
    JWT_SECRET: 'x'.repeat(32),
  };

  it('normalise l’email et calcule les audiences Google', () => {
    const config = loadConfig({
      ...base,
      GOOGLE_CLIENT_ID: 'web-id',
      GOOGLE_CLIENT_SECRET: 's',
      GOOGLE_REDIRECT_URI: 'http://localhost:3000/v1/auth/google/callback',
      GOOGLE_NATIVE_CLIENT_IDS: 'android-id, desktop-id',
    });
    expect(config.auth.ownerEmail).toBe('owner@example.com');
    expect(config.auth.googleAudiences).toEqual(['web-id', 'android-id', 'desktop-id']);
  });

  it('exige le client Google en production', () => {
    expect(() => loadConfig({ ...base, NODE_ENV: 'production' })).toThrow(/GOOGLE_CLIENT_ID/);
  });

  it('refuse un JWT_SECRET trop court', () => {
    expect(() => loadConfig({ ...base, JWT_SECRET: 'court' })).toThrow(/JWT_SECRET/);
  });
});

describe('loadConfig : variables vides', () => {
  it('ignore les variables vides et accepte GOOGLE_REDIRECT_URI seul', () => {
    const config = loadConfig({
      DATABASE_URL: 'postgres://u:p@localhost:5432/db',
      OWNER_EMAIL: 'owner@example.com',
      JWT_SECRET: 'x'.repeat(32),
      GOOGLE_CLIENT_ID: '',
      GOOGLE_CLIENT_SECRET: '',
      GOOGLE_REDIRECT_URI: 'http://localhost:3000/v1/auth/google/callback',
      GOOGLE_NATIVE_CLIENT_IDS: '',
    });
    expect(config.auth.googleWeb).toBeNull();
    expect(config.auth.googleAudiences).toEqual([]);
  });
});
