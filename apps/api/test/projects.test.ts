import {
  PROJECT_RETENTION_DAYS,
  type ApiError,
  type DeletedProject,
  type Language,
  type Project,
  type ProjectBloc,
  type ProjectDetail,
  type ProjectFinished,
  type Stack,
  type Status,
  type Ticket,
} from '@dashboard/shared';
import { describe, expect, it } from 'vitest';
import { deleteProject, purgeDeletedProjects } from '../src/data/database/projects/projects.mutations.ts';
import { project } from '../src/data/database/projects/projects.tables.ts';
import { label, ticket } from '../src/data/database/tickets/tickets.tables.ts';
import { purgeLimit } from '../src/features/projects/projects.dto.ts';
import { setupTestApp } from './helpers.ts';

const { request, db } = setupTestApp();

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

  it('couleur : bleue par défaut, choisie à la création, modifiable, parmi sept', async () => {
    const plain = await request<Project>('POST', '/v1/projects', { name: 'Sans couleur' });
    expect(plain.body.color).toBe('blue');

    const olive = await request<Project>('POST', '/v1/projects', { name: 'Olive', color: 'olive' });
    expect(olive.body.color).toBe('olive');

    const updated = await request<Project>('PATCH', `/v1/projects/${olive.body.id}`, { color: 'grey' });
    expect(updated.body.color).toBe('grey');
    // Un autre champ modifié ne la change pas.
    const dated = await request<Project>('PATCH', `/v1/projects/${olive.body.id}`, {
      startDate: '2026-12-01',
    });
    expect(dated.body.color).toBe('grey');

    expect((await request('POST', '/v1/projects', { name: 'Ambre', color: 'amber' })).status).toBe(400);
    expect((await request('PATCH', `/v1/projects/${olive.body.id}`, { color: '#5A78C8' })).status).toBe(400);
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

  it('publication : une traduction complète suffit, et un projet publié doit en garder une', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'Portfolio' });

    const refused = await request<ApiError>('PATCH', `/v1/projects/${project.id}`, { isPublic: true });
    expect(refused.status).toBe(422);
    expect(refused.body.error.code).toBe('PUBLICATION_INCOMPLETE');

    const fr = await request('PUT', `/v1/projects/${project.id}/translations/fr`, {
      slug: 'portfolio',
      title: 'Portfolio',
      metaTitle: 'Portfolio',
      metaDescription: 'Mon portfolio',
    });
    expect(fr.status).toBe(200);

    const published = await request<Project>('PATCH', `/v1/projects/${project.id}`, { isPublic: true });
    expect(published.status).toBe(200);
    expect(published.body.isPublic).toBe(true);

    // fr est sa seule traduction complète : impossible de la vider.
    const removing = await request<ApiError>('PUT', `/v1/projects/${project.id}/translations/fr`, {
      slug: 'portfolio',
      title: 'Portfolio',
      metaTitle: null,
    });
    expect(removing.status).toBe(422);

    // Une fois en complète, fr peut perdre ses meta.
    await request('PUT', `/v1/projects/${project.id}/translations/en`, {
      slug: 'portfolio',
      title: 'Portfolio',
      metaTitle: 'Portfolio',
      metaDescription: 'My portfolio',
    });
    const allowed = await request('PUT', `/v1/projects/${project.id}/translations/fr`, {
      slug: 'portfolio',
      title: 'Portfolio',
      metaTitle: null,
    });
    expect(allowed.status).toBe(200);
  });

  it('suppression d’une traduction : interdite pour la langue par défaut', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'Bilingue' });

    const fr = await request<ApiError>('DELETE', `/v1/projects/${project.id}/translations/fr`);
    expect(fr.status).toBe(422);
    expect(fr.body.error.code).toBe('REFERENCE_TRANSLATION');

    const en = await request<Project>('DELETE', `/v1/projects/${project.id}/translations/en`);
    expect(en.status).toBe(200);
    expect(en.body.translations.map((t) => t.languageCode)).toEqual(['fr']);

    expect((await request('DELETE', `/v1/projects/${project.id}/translations/en`)).status).toBe(404);
  });

  it('déplacement : renumérote l’ordre des projets', async () => {
    const ids: string[] = [];
    for (const name of ['A', 'B', 'C']) {
      ids.push((await request<Project>('POST', '/v1/projects', { name })).body.id);
    }
    const [a, b, c] = ids;

    const moved = await request<Project>('POST', `/v1/projects/${c}/move`, { position: 0 });
    expect(moved.status).toBe(200);
    expect(moved.body.position).toBe(0);

    const { body: list } = await request<Project[]>('GET', '/v1/projects');
    expect(list.map((p) => p.id)).toEqual([c, a, b]);
    expect(list.map((p) => p.position)).toEqual([0, 1, 2]);

    // Une position hors limites place le projet en dernier.
    await request('POST', `/v1/projects/${c}/move`, { position: 99 });
    const { body: after } = await request<Project[]>('GET', '/v1/projects');
    expect(after.map((p) => p.id)).toEqual([a, b, c]);

    // position n'est plus modifiable par PATCH.
    const patch = await request('PATCH', `/v1/projects/${a}`, { position: 2 });
    expect(patch.status).toBe(200);
    expect((await request<Project>('GET', `/v1/projects/${a}`)).body.position).toBe(0);
  });

  it('traduction dans une langue inconnue → 404', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'X' });
    const res = await request('PUT', `/v1/projects/${project.id}/translations/de`, { slug: 'x', title: 'X' });
    expect(res.status).toBe(404);
  });

  it('suppression : le projet part avec ses tickets et disparaît partout', async () => {
    const names = ['Premier', 'Avec tickets', 'Dernier'];
    const created = [];
    for (const name of names) created.push((await request<Project>('POST', '/v1/projects', { name })).body);
    const [, project] = created;
    if (!project) throw new Error('projet attendu');
    await request('POST', `/v1/projects/${project.id}/tickets`, { name: 'Tâche' });
    await request('POST', `/v1/projects/${project.id}/labels`, {
      name: 'Serveur',
      slug: 'serveur',
      color: '#3b82f6',
    });

    expect((await request('DELETE', `/v1/projects/${project.id}`)).status).toBe(204);

    // Les autres se resserrent ; le projet ne répond plus, ses tickets non plus.
    const { body: left } = await request<Project[]>('GET', '/v1/projects');
    expect(left.map((p) => [p.translations[0]?.title, p.position])).toEqual([
      ['Premier', 0],
      ['Dernier', 1],
    ]);
    expect((await request('GET', `/v1/projects/${project.id}`)).status).toBe(404);
    expect((await request('PATCH', `/v1/projects/${project.id}`, { color: 'olive' })).status).toBe(404);
    expect((await request('POST', `/v1/projects/${project.id}/move`, { position: 0 })).status).toBe(404);
    expect((await request('GET', `/v1/projects/${project.id}/tickets`)).status).toBe(404);
    expect((await request('DELETE', `/v1/projects/${project.id}`)).status).toBe(404);

    // Son adresse reste réservée : un projet du même nom en prend une autre.
    const again = await request<Project>('POST', '/v1/projects', { name: 'Avec tickets' });
    expect(again.body.translations[0]?.slug).toBe('avec-tickets-2');
    expect(again.body.position).toBe(2);
  });

  it('projets supprimés : listés avec leur date d’effacement, puis restaurés à leur place', async () => {
    const created = [];
    for (const name of ['Premier', 'Ancien essai', 'Dernier']) {
      created.push((await request<Project>('POST', '/v1/projects', { name })).body);
    }
    const [, project] = created;
    if (!project) throw new Error('projet attendu');
    await request('POST', `/v1/projects/${project.id}/tickets`, { name: 'Tâche' });
    expect((await request<DeletedProject[]>('GET', '/v1/projects/deleted')).body).toEqual([]);

    await request('DELETE', `/v1/projects/${project.id}`);
    const { status, body: deleted } = await request<DeletedProject[]>('GET', '/v1/projects/deleted');
    expect(status).toBe(200);
    expect(deleted.map((p) => p.id)).toEqual([project.id]);
    const [gone] = deleted;
    if (!gone) throw new Error('projet supprimé attendu');
    expect(gone.translations[0]?.title).toBe('Ancien essai');
    const kept = new Date(gone.purgeAt).getTime() - new Date(gone.deletedAt).getTime();
    expect(kept).toBe(PROJECT_RETENTION_DAYS * 24 * 60 * 60 * 1000);

    // Un projet qui n'est pas supprimé ne se restaure pas.
    expect((await request('POST', `/v1/projects/${created[0]?.id ?? ''}/restore`)).status).toBe(404);

    const restored = await request<Project>('POST', `/v1/projects/${project.id}/restore`);
    expect(restored.status).toBe(200);
    expect(restored.body).toMatchObject({ id: project.id, position: 1 });
    const { body: all } = await request<Project[]>('GET', '/v1/projects');
    expect(all.map((p) => p.translations[0]?.title)).toEqual(['Premier', 'Ancien essai', 'Dernier']);
    expect((await request<unknown[]>('GET', `/v1/projects/${project.id}/tickets`)).body).toHaveLength(1);
    expect((await request<DeletedProject[]>('GET', '/v1/projects/deleted')).body).toEqual([]);
  });

  it('fin d’un projet : la date et les tickets ouverts archivés d’un coup, puis défaits', async () => {
    const { body: project } = await request<Project>('POST', '/v1/projects', { name: 'À finir' });
    const { body: other } = await request<Project>('POST', '/v1/projects', { name: 'Autre' });
    const statuses = (await request<Status[]>('GET', '/v1/statuses')).body;
    const statusId = (slug: string) => statuses.find((status) => status.slug === slug)?.id;
    const add = async (projectId: string, name: string, more: object = {}) =>
      (await request<Ticket>('POST', `/v1/projects/${projectId}/tickets`, { name, ...more })).body;
    const todo = await add(project.id, 'À faire');
    const doing = await add(project.id, 'En cours', { statusId: statusId('in-progress') });
    await add(project.id, 'Terminé', { statusId: statusId('done') });
    await add(project.id, 'Sous-ticket', { parentId: todo.id });
    const old = await add(project.id, 'Déjà archivé');
    await request('PATCH', `/v1/tickets/${old.id}`, { isArchived: true });
    const elsewhere = await add(other.id, 'Ailleurs');
    const archived = async (projectId: string) =>
      (await request<Ticket[]>('GET', `/v1/projects/${projectId}/tickets?includeArchived=true`)).body
        .filter((ticket) => ticket.isArchived)
        .map((ticket) => ticket.name)
        .sort();

    // Sans archivage : seule la date change.
    const kept = await request<ProjectFinished>('POST', `/v1/projects/${project.id}/finish`, {
      endDate: '2026-12-28',
      archiveOpenTickets: false,
    });
    expect(kept.status).toBe(200);
    expect(kept.body.project.endDate).toBe('2026-12-28');
    expect(kept.body.archivedTicketIds).toEqual([]);
    expect(await archived(project.id)).toEqual(['Déjà archivé']);

    // Avec : les tickets de premier niveau à faire et en cours, pas les autres.
    const finished = await request<ProjectFinished>('POST', `/v1/projects/${project.id}/finish`, {
      endDate: '2026-12-30',
      archiveOpenTickets: true,
    });
    expect(finished.body.project.endDate).toBe('2026-12-30');
    expect([...finished.body.archivedTicketIds].sort()).toEqual([todo.id, doing.id].sort());
    expect(await archived(project.id)).toEqual(['Déjà archivé', 'En cours', 'À faire'].sort());
    expect(await archived(other.id)).toEqual([]);

    // Défaire : la date d'avant, et ces tickets-là seulement. Celui d'un autre projet est ignoré.
    await request('PATCH', `/v1/tickets/${elsewhere.id}`, { isArchived: true });
    const reopened = await request<Project>('POST', `/v1/projects/${project.id}/reopen`, {
      endDate: null,
      ticketIds: [...finished.body.archivedTicketIds, elsewhere.id],
    });
    expect(reopened.status).toBe(200);
    expect(reopened.body.endDate).toBeNull();
    expect(await archived(project.id)).toEqual(['Déjà archivé']);
    expect(await archived(other.id)).toEqual(['Ailleurs']);

    // Un projet inconnu ou supprimé, une date illisible.
    const bad = await request('POST', `/v1/projects/${project.id}/finish`, {
      endDate: 'demain',
      archiveOpenTickets: true,
    });
    expect(bad.status).toBe(400);
    await request('DELETE', `/v1/projects/${project.id}`);
    const body = { endDate: '2026-12-30', archiveOpenTickets: true };
    expect((await request('POST', `/v1/projects/${project.id}/finish`, body)).status).toBe(404);
    const undo = { endDate: null, ticketIds: [] };
    expect((await request('POST', `/v1/projects/${project.id}/reopen`, undo)).status).toBe(404);
  });

  it('effacement : au bout du délai, le projet et ses tickets n’existent plus', async () => {
    const { body: old } = await request<Project>('POST', '/v1/projects', { name: 'Vieux' });
    const { body: recent } = await request<Project>('POST', '/v1/projects', { name: 'Récent' });
    const { body: alive } = await request<Project>('POST', '/v1/projects', { name: 'Vivant' });
    for (const p of [old, recent, alive]) {
      await request('POST', `/v1/projects/${p.id}/tickets`, { name: 'Tâche' });
      await request('POST', `/v1/projects/${p.id}/labels`, {
        name: 'Serveur',
        slug: 'serveur',
        color: '#3b82f6',
      });
    }
    const now = new Date('2026-12-31T12:00:00.000Z');
    const day = 24 * 60 * 60 * 1000;
    await deleteProject(db, old.id, new Date(now.getTime() - 31 * day));
    await deleteProject(db, recent.id, new Date(now.getTime() - 29 * day));

    expect(await purgeDeletedProjects(db, purgeLimit(now))).toBe(1);

    const count = async (table: typeof project | typeof ticket | typeof label) =>
      (await db.select().from(table)).length;
    expect(await count(project)).toBe(2);
    expect(await count(ticket)).toBe(2);
    expect(await count(label)).toBe(2);
    expect((await request<DeletedProject[]>('GET', '/v1/projects/deleted')).body.map((p) => p.id)).toEqual([
      recent.id,
    ]);
    // L'adresse du projet effacé est de nouveau libre.
    const again = await request<Project>('POST', '/v1/projects', { name: 'Vieux' });
    expect(again.body.translations[0]?.slug).toBe('vieux');
  });
});

describe('blocs', () => {
  const newProject = async () =>
    (await request<Project>('POST', '/v1/projects', { name: 'Avec blocs' })).body;
  const text = (title: string, position?: number) => ({
    kind: 'text',
    ...(position === undefined ? {} : { position }),
    translations: [{ languageCode: 'fr', title, content: `Contenu ${title}` }],
  });
  const blocTitles = async (projectId: string) =>
    (await request<ProjectBloc[]>('GET', `/v1/projects/${projectId}/blocs`)).body.map((b) => [
      b.translations[0]?.title,
      b.position,
    ]);

  it('crée en fin de liste ou à une position, et le détail du projet inclut les blocs', async () => {
    const project = await newProject();
    const one = await request<ProjectBloc>('POST', `/v1/projects/${project.id}/blocs`, text('Un'));
    expect(one.status).toBe(201);
    expect(one.body).toMatchObject({ kind: 'text', position: 0, integrationUrl: null });
    await request('POST', `/v1/projects/${project.id}/blocs`, text('Trois'));
    await request('POST', `/v1/projects/${project.id}/blocs`, text('Deux', 1));

    expect(await blocTitles(project.id)).toEqual([
      ['Un', 0],
      ['Deux', 1],
      ['Trois', 2],
    ]);

    const { body: detail } = await request<ProjectDetail>('GET', `/v1/projects/${project.id}`);
    expect(detail.blocs.map((b) => b.position)).toEqual([0, 1, 2]);
  });

  it('demo et video exigent une intégration, carousel est refusé', async () => {
    const project = await newProject();
    const base = { translations: [{ languageCode: 'fr', title: 'Démo', content: 'Essayez' }] };

    expect(
      (await request('POST', `/v1/projects/${project.id}/blocs`, { kind: 'demo', ...base })).status,
    ).toBe(400);
    expect(
      (await request('POST', `/v1/projects/${project.id}/blocs`, { kind: 'carousel', ...base })).status,
    ).toBe(400);

    const demo = await request<ProjectBloc>('POST', `/v1/projects/${project.id}/blocs`, {
      kind: 'demo',
      integrationUrl: 'https://demo.example.com',
      ...base,
    });
    expect(demo.status).toBe(201);

    const patched = await request<ProjectBloc>('PATCH', `/v1/blocs/${demo.body.id}`, {
      integrationUrl: 'https://demo2.example.com',
    });
    expect(patched.body.integrationUrl).toBe('https://demo2.example.com');

    const { body: textBloc } = await request<ProjectBloc>(
      'POST',
      `/v1/projects/${project.id}/blocs`,
      text('Texte'),
    );
    const refused = await request<ApiError>('PATCH', `/v1/blocs/${textBloc.id}`, {
      integrationUrl: 'https://x.example.com',
    });
    expect(refused.status).toBe(422);
    expect(refused.body.error.code).toBe('BLOC_WITHOUT_INTEGRATION');
  });

  it('traductions : langues connues, sans doublon, et au moins une conservée', async () => {
    const project = await newProject();
    const unknown = await request<ApiError>('POST', `/v1/projects/${project.id}/blocs`, {
      kind: 'text',
      translations: [{ languageCode: 'de', title: 'T', content: 'C' }],
    });
    expect(unknown.body.error.code).toBe('UNKNOWN_LANGUAGE');
    const duplicate = await request<ApiError>('POST', `/v1/projects/${project.id}/blocs`, {
      kind: 'text',
      translations: [
        { languageCode: 'fr', title: 'T', content: 'C' },
        { languageCode: 'fr', title: 'T', content: 'C' },
      ],
    });
    expect(duplicate.body.error.code).toBe('DUPLICATE_LANGUAGE');

    const { body: bloc } = await request<ProjectBloc>(
      'POST',
      `/v1/projects/${project.id}/blocs`,
      text('Texte'),
    );
    const en = await request<ProjectBloc>('PUT', `/v1/blocs/${bloc.id}/translations/en`, {
      title: 'Text',
      content: 'Content',
    });
    expect(en.body.translations.map((t) => t.languageCode)).toEqual(['en', 'fr']);

    expect((await request('DELETE', `/v1/blocs/${bloc.id}/translations/fr`)).status).toBe(200);
    const last = await request<ApiError>('DELETE', `/v1/blocs/${bloc.id}/translations/en`);
    expect(last.status).toBe(422);
    expect(last.body.error.code).toBe('LAST_TRANSLATION');
  });

  it('déplacement et suppression renumérotent les blocs', async () => {
    const project = await newProject();
    const ids: string[] = [];
    for (const title of ['A', 'B', 'C', 'D']) {
      ids.push((await request<ProjectBloc>('POST', `/v1/projects/${project.id}/blocs`, text(title))).body.id);
    }

    const moved = await request<ProjectBloc>('POST', `/v1/blocs/${ids[3] ?? ''}/move`, { position: 1 });
    expect(moved.body.position).toBe(1);
    expect(await blocTitles(project.id)).toEqual([
      ['A', 0],
      ['D', 1],
      ['B', 2],
      ['C', 3],
    ]);

    expect((await request('DELETE', `/v1/blocs/${ids[0] ?? ''}`)).status).toBe(204);
    expect(await blocTitles(project.id)).toEqual([
      ['D', 0],
      ['B', 1],
      ['C', 2],
    ]);
    expect((await request('DELETE', `/v1/blocs/${ids[0] ?? ''}`)).status).toBe(404);
  });
});
