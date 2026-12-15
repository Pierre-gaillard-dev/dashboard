import type { ApiError, Language, Project, Stack } from '@dashboard/shared';
import { describe, expect, it } from 'vitest';
import { setupTestApp } from './helpers.ts';

const { request } = setupTestApp();

describe('core', () => {
  it('GET /health', async () => {
    expect(await request('GET', '/health')).toMatchObject({ status: 200, body: { status: 'ok' } });
  });

  it('GET /v1/languages renvoie les langues initiales', async () => {
    const { body } = await request<Language[]>('GET', '/v1/languages');
    expect(body.map((l) => l.code)).toEqual(['en', 'fr']);
  });

  it('route inconnue → 404 au format du contrat', async () => {
    const { status, body } = await request<ApiError>('GET', '/v1/nope');
    expect(status).toBe(404);
    expect(body.error.code).toBe('NOT_FOUND');
  });

  it('expose le document OpenAPI', async () => {
    const { status, body } = await request<{ openapi: string }>('GET', '/openapi.json');
    expect(status).toBe(200);
    expect(body.openapi).toBe('3.1.0');
  });
});

describe('stacks', () => {
  const ts = { title: 'TypeScript', slug: 'typescript', color: '#3178c6' };

  it('crée, liste, modifie et supprime', async () => {
    const created = await request<Stack>('POST', '/v1/stacks', ts);
    expect(created.status).toBe(201);

    const updated = await request<Stack>('PATCH', `/v1/stacks/${created.body.id}`, { color: '#000000' });
    expect(updated.body).toMatchObject({ ...ts, color: '#000000' });

    expect((await request<Stack[]>('GET', '/v1/stacks')).body).toHaveLength(1);
    expect((await request('DELETE', `/v1/stacks/${created.body.id}`)).status).toBe(204);
    expect((await request('DELETE', `/v1/stacks/${created.body.id}`)).status).toBe(404);
  });

  it('refuse un slug déjà pris (409)', async () => {
    await request('POST', '/v1/stacks', ts);
    const { status, body } = await request<ApiError>('POST', '/v1/stacks', ts);
    expect(status).toBe(409);
    expect(body.error.code).toBe('SLUG_TAKEN');
  });

  it('valide le corps (400 avec le détail)', async () => {
    const { status, body } = await request<ApiError>('POST', '/v1/stacks', { ...ts, color: 'bleu' });
    expect(status).toBe(400);
    expect(body.error.code).toBe('VALIDATION_ERROR');
    expect(body.error.issues?.[0]?.path).toBe('color');
  });
});

describe('projects', () => {
  it('le nom remplit titre et slug en fr et en ; projet privé en dernière position', async () => {
    const first = await request<Project>('POST', '/v1/projects', { name: 'Dashboard Overkill' });
    expect(first.status).toBe(201);
    expect(first.body).toMatchObject({ isPublic: false, position: 0 });
    expect(first.body.translations).toEqual([
      {
        languageCode: 'en',
        slug: 'dashboard-overkill',
        title: 'Dashboard Overkill',
        metaTitle: null,
        metaDescription: null,
      },
      {
        languageCode: 'fr',
        slug: 'dashboard-overkill',
        title: 'Dashboard Overkill',
        metaTitle: null,
        metaDescription: null,
      },
    ]);

    const second = await request<Project>('POST', '/v1/projects', { name: 'Dashboard Overkill' });
    expect(second.body.position).toBe(1);
    expect(second.body.translations[0]?.slug).toBe('dashboard-overkill-2');
  });

  it('associe des stacks existantes et refuse les inconnues', async () => {
    const stack = await request<Stack>('POST', '/v1/stacks', {
      title: 'Hono',
      slug: 'hono',
      color: '#ff5b11',
    });
    const ok = await request<Project>('POST', '/v1/projects', { name: 'Api', stackIds: [stack.body.id] });
    expect(ok.body.stackIds).toEqual([stack.body.id]);

    const ko = await request<ApiError>('POST', '/v1/projects', {
      name: 'Api',
      stackIds: ['00000000-0000-4000-8000-000000000000'],
    });
    expect(ko.status).toBe(422);
    expect(ko.body.error.code).toBe('UNKNOWN_STACK');
  });

  it('publication : refusée sans meta, acceptée une fois les traductions complètes', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'Portfolio' });

    const refused = await request<ApiError>('PATCH', `/v1/projects/${project.id}`, { isPublic: true });
    expect(refused.status).toBe(422);
    expect(refused.body.error.code).toBe('PUBLICATION_INCOMPLETE');

    for (const languageCode of ['fr', 'en']) {
      const res = await request('PUT', `/v1/projects/${project.id}/translations/${languageCode}`, {
        slug: `portfolio-${languageCode}`,
        title: 'Portfolio',
        metaTitle: 'Portfolio',
        metaDescription: 'Mon portfolio',
      });
      expect(res.status).toBe(200);
    }

    const published = await request<Project>('PATCH', `/v1/projects/${project.id}`, { isPublic: true });
    expect(published.status).toBe(200);
    expect(published.body.isPublic).toBe(true);

    // Un projet publié ne peut pas perdre ses meta.
    const removing = await request<ApiError>('PUT', `/v1/projects/${project.id}/translations/fr`, {
      slug: 'portfolio-fr',
      title: 'Portfolio',
      metaTitle: null,
    });
    expect(removing.status).toBe(422);
  });

  it('traduction dans une langue inconnue → 404', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'X' });
    const res = await request('PUT', `/v1/projects/${project.id}/translations/de`, { slug: 'x', title: 'X' });
    expect(res.status).toBe(404);
  });

  it('suppression refusée tant que le projet a des tickets', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'Avec tickets' });
    await request('POST', `/v1/projects/${project.id}/tickets`, { name: 'Tâche' });

    const res = await request<ApiError>('DELETE', `/v1/projects/${project.id}`);
    expect(res.status).toBe(409);
    expect(res.body.error.code).toBe('PROJECT_IN_USE');
  });
});
