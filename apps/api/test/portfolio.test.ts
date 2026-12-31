import type { ApiError, PortfolioProject, PortfolioProjectSummary, Project, Stack } from '@dashboard/shared';
import { describe, expect, it } from 'vitest';
import { PORTFOLIO_API_KEY, setupTestApp } from './helpers.ts';

const { request, config } = setupTestApp();

/** Requête du portfolio : clé X-API-Key, sans session du propriétaire. */
const portfolio = <T>(path: string, key: string | null = PORTFOLIO_API_KEY) =>
  request<T>('GET', `/v1/external/portfolio${path}`, undefined, {
    auth: false,
    headers: key === null ? {} : { 'x-api-key': key },
  });

const meta = (languageCode: string, slug: string) => ({
  slug,
  title: `Titre ${languageCode}`,
  metaTitle: `Meta ${languageCode}`,
  metaDescription: `Description ${languageCode}`,
});

/** Projet publié en fr (et en en si demandé), avec une stack et deux blocs. */
const publishProject = async (name: string, options: { en?: boolean } = {}) => {
  const { body: stack } = await request<Stack>('POST', '/v1/stacks', {
    title: `Stack ${name}`,
    slug: `stack-${name.toLowerCase()}`,
    color: '#123456',
  });
  const { body: project } = await request<Project>('POST', '/v1/projects', { name, stackIds: [stack.id] });
  await request('PUT', `/v1/projects/${project.id}/translations/fr`, meta('fr', `${name.toLowerCase()}-fr`));
  if (options.en) {
    await request(
      'PUT',
      `/v1/projects/${project.id}/translations/en`,
      meta('en', `${name.toLowerCase()}-en`),
    );
  }
  await request('POST', `/v1/projects/${project.id}/blocs`, {
    kind: 'text',
    translations: [
      { languageCode: 'fr', title: 'Intro', content: 'Bonjour' },
      { languageCode: 'en', title: 'Intro', content: 'Hello' },
    ],
  });
  await request('POST', `/v1/projects/${project.id}/blocs`, {
    kind: 'video',
    integrationUrl: 'https://video.example.com',
    translations: [{ languageCode: 'fr', title: 'Vidéo', content: 'Seulement en français' }],
  });
  await request('PATCH', `/v1/projects/${project.id}`, { isPublic: true });
  return project;
};

describe('portfolio : accès', () => {
  it('exige la clé X-API-Key, et ignore la session du propriétaire', async () => {
    const missing = await portfolio<ApiError>('/projects', null);
    expect(missing.status).toBe(401);
    expect(missing.body.error.code).toBe('INVALID_API_KEY');
    expect((await portfolio('/projects', 'mauvaise-cle')).status).toBe(401);

    const withSessionOnly = await request('GET', '/v1/external/portfolio/projects');
    expect(withSessionOnly.status).toBe(401);

    expect((await portfolio('/projects')).status).toBe(200);
  });

  it('la clé ne donne pas accès aux routes du propriétaire', async () => {
    const res = await request('GET', '/v1/projects', undefined, {
      auth: false,
      headers: { 'x-api-key': PORTFOLIO_API_KEY },
    });
    expect(res.status).toBe(401);
  });

  it('503 si aucune clé n’est configurée', async () => {
    const saved = config.external.portfolioApiKey;
    config.external.portfolioApiKey = null;
    try {
      const res = await portfolio<ApiError>('/projects');
      expect(res.status).toBe(503);
      expect(res.body.error.code).toBe('PORTFOLIO_NOT_CONFIGURED');
    } finally {
      config.external.portfolioApiKey = saved;
    }
  });
});

describe('portfolio : contenu', () => {
  it('liste les projets publiés dans la langue, avec leurs stacks', async () => {
    await publishProject('Alpha', { en: true });
    await publishProject('Beta');
    await request('POST', '/v1/projects', { name: 'Brouillon' });

    const fr = await portfolio<PortfolioProjectSummary[]>('/projects');
    expect(fr.body.map((p) => p.slug)).toEqual(['alpha-fr', 'beta-fr']);
    expect(fr.body[0]).toMatchObject({
      languageCode: 'fr',
      title: 'Titre fr',
      metaTitle: 'Meta fr',
      stacks: [{ title: 'Stack Alpha', slug: 'stack-alpha', color: '#123456' }],
    });

    // Beta n'a pas de traduction en complète : absent en anglais.
    const en = await portfolio<PortfolioProjectSummary[]>('/projects?lang=en');
    expect(en.body.map((p) => p.slug)).toEqual(['alpha-en']);

    expect((await portfolio('/projects?lang=de')).status).toBe(404);
  });

  it('page d’un projet : blocs traduits dans la langue et autres langues publiées', async () => {
    await publishProject('Alpha', { en: true });

    const fr = await portfolio<PortfolioProject>('/projects/alpha-fr');
    expect(fr.status).toBe(200);
    expect(fr.body.blocs.map((b) => [b.kind, b.content])).toEqual([
      ['text', 'Bonjour'],
      ['video', 'Seulement en français'],
    ]);
    expect(fr.body.blocs[1]?.integrationUrl).toBe('https://video.example.com');
    expect(fr.body.alternates).toEqual([{ languageCode: 'en', slug: 'alpha-en' }]);

    // Le bloc vidéo n'a pas de traduction en : il n'apparaît pas.
    const en = await portfolio<PortfolioProject>('/projects/alpha-en?lang=en');
    expect(en.body.blocs.map((b) => b.content)).toEqual(['Hello']);
    expect(en.body.alternates).toEqual([{ languageCode: 'fr', slug: 'alpha-fr' }]);

    // Le slug est celui de la langue demandée.
    expect((await portfolio('/projects/alpha-en')).status).toBe(404);
  });

  it('un projet dépublié disparaît', async () => {
    const project = await publishProject('Alpha');
    await request('PATCH', `/v1/projects/${project.id}`, { isPublic: false });

    expect((await portfolio<PortfolioProjectSummary[]>('/projects')).body).toEqual([]);
    expect((await portfolio('/projects/alpha-fr')).status).toBe(404);
  });

  it('un projet supprimé disparaît, et revient s’il est restauré', async () => {
    const project = await publishProject('Alpha');
    await request('DELETE', `/v1/projects/${project.id}`);

    expect((await portfolio<PortfolioProjectSummary[]>('/projects')).body).toEqual([]);
    expect((await portfolio('/projects/alpha-fr')).status).toBe(404);

    await request('POST', `/v1/projects/${project.id}/restore`);
    expect((await portfolio('/projects/alpha-fr')).status).toBe(200);
  });
});
