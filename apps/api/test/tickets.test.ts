import type { ApiError, Label, Project, Status, Ticket } from '@dashboard/shared';
import { beforeEach, describe, expect, it } from 'vitest';
import { setupTestApp } from './helpers.ts';

const { request } = setupTestApp();

let project: Project;
let statuses: Record<'todo' | 'inProgress' | 'done', Status>;

const createTicket = async (body: Record<string, unknown>) => {
  const res = await request<Ticket>('POST', `/v1/projects/${project.id}/tickets`, body);
  expect(res.status).toBe(201);
  return res.body;
};

const move = (id: string, body: Record<string, unknown>) =>
  request<Ticket>('POST', `/v1/tickets/${id}/move`, body);

const listTickets = async () => (await request<Ticket[]>('GET', `/v1/projects/${project.id}/tickets`)).body;

const namesInOrder = (tickets: Ticket[], filter: (t: Ticket) => boolean) =>
  tickets
    .filter(filter)
    .sort((a, b) => a.position - b.position)
    .map((t) => t.name);

beforeEach(async () => {
  project = (await request<Project>('POST', '/v1/projects', { name: 'Kanban' })).body;
  const list = (await request<Status[]>('GET', '/v1/statuses')).body;
  const bySlug = (slug: string) => {
    const status = list.find((s) => s.slug === slug);
    if (!status) throw new Error(`statut ${slug} absent`);
    return status;
  };
  statuses = { todo: bySlug('todo'), inProgress: bySlug('in-progress'), done: bySlug('done') };
});

describe('statuses', () => {
  it('ajoute un statut en dernière colonne', async () => {
    const res = await request<Status>('POST', '/v1/statuses', {
      slug: 'review',
      name: 'Relecture',
      category: 'in_progress',
      color: '#a855f7',
    });
    expect(res.body.position).toBe(3);
  });

  it('refuse de supprimer un statut utilisé', async () => {
    await createTicket({ name: 'T' });
    const res = await request<ApiError>('DELETE', `/v1/statuses/${statuses.todo.id}`);
    expect(res.status).toBe(409);
    expect(res.body.error.code).toBe('STATUS_IN_USE');
  });
});

describe('labels', () => {
  it('sont propres à un projet', async () => {
    const label = await request<Label>('POST', `/v1/projects/${project.id}/labels`, {
      slug: 'bug',
      name: 'Bug',
      color: '#ef4444',
    });
    expect(label.status).toBe(201);

    const other = (await request<Project>('POST', '/v1/projects', { name: 'Autre' })).body;
    const res = await request<ApiError>('POST', `/v1/projects/${other.id}/tickets`, {
      name: 'T',
      labelIds: [label.body.id],
    });
    expect(res.status).toBe(422);
    expect(res.body.error.code).toBe('UNKNOWN_LABEL');
  });
});

describe('tickets', () => {
  it('se crée par défaut dans le premier statut todo, en fin de colonne', async () => {
    const a = await createTicket({ name: 'A', priority: 'high', body: '# Markdown' });
    const b = await createTicket({ name: 'B' });
    expect(a).toMatchObject({ statusId: statuses.todo.id, position: 0, parentId: null, startDate: null });
    expect(b.position).toBe(1);
  });

  it('sous-tickets : ordonnés dans leur parent, supprimés avec lui', async () => {
    const parent = await createTicket({ name: 'v1.2' });
    const child1 = await createTicket({ name: 'Sous 1', parentId: parent.id });
    const child2 = await createTicket({ name: 'Sous 2', parentId: parent.id });
    await createTicket({ name: 'Petit-enfant', parentId: child1.id });
    expect([child1.position, child2.position]).toEqual([0, 1]);

    expect((await request('DELETE', `/v1/tickets/${parent.id}`)).status).toBe(204);
    expect(await listTickets()).toEqual([]);
  });

  it('dates automatiques au changement de statut', async () => {
    const t = await createTicket({ name: 'T' });

    const started = (await move(t.id, { statusId: statuses.inProgress.id })).body;
    expect(started.startDate).not.toBeNull();
    expect(started.endDate).toBeNull();

    const finished = (await move(t.id, { statusId: statuses.done.id })).body;
    expect(finished.startDate).toBe(started.startDate);
    expect(finished.endDate).not.toBeNull();

    const reopened = (await move(t.id, { statusId: statuses.todo.id })).body;
    expect(reopened.endDate).toBeNull();
    expect(reopened.startDate).toBe(started.startDate);
  });

  it('glisser-déposer : réordonne la colonne et resserre l’ancienne', async () => {
    const a = await createTicket({ name: 'A' });
    await createTicket({ name: 'B' });
    const c = await createTicket({ name: 'C' });

    await move(c.id, { position: 0 });
    let tickets = await listTickets();
    expect(namesInOrder(tickets, (t) => t.statusId === statuses.todo.id)).toEqual(['C', 'A', 'B']);

    await move(a.id, { statusId: statuses.inProgress.id, position: 0 });
    tickets = await listTickets();
    const todo = tickets.filter((t) => t.statusId === statuses.todo.id);
    expect(namesInOrder(tickets, (t) => t.statusId === statuses.todo.id)).toEqual(['C', 'B']);
    expect(todo.map((t) => t.position).sort()).toEqual([0, 1]);
    expect(namesInOrder(tickets, (t) => t.statusId === statuses.inProgress.id)).toEqual(['A']);
  });

  it('changer de parent : devient sous-ticket puis remonte en premier niveau', async () => {
    const parent = await createTicket({ name: 'Parent' });
    const t = await createTicket({ name: 'T' });

    const child = (await move(t.id, { parentId: parent.id })).body;
    expect(child).toMatchObject({ parentId: parent.id, position: 0 });

    const back = (await move(t.id, { parentId: null })).body;
    expect(back.parentId).toBeNull();
    expect(back.position).toBe(1);
  });

  it('refuse un cycle dans la hiérarchie', async () => {
    const a = await createTicket({ name: 'A' });
    const b = await createTicket({ name: 'B', parentId: a.id });
    const c = await createTicket({ name: 'C', parentId: b.id });

    for (const parentId of [a.id, c.id]) {
      const res = await request<ApiError>('POST', `/v1/tickets/${a.id}/move`, { parentId });
      expect(res.status).toBe(422);
      expect(res.body.error.code).toBe('INVALID_PARENT');
    }
  });

  it('archivage manuel : masqué par défaut, visible avec includeArchived', async () => {
    const t = await createTicket({ name: 'Vieux' });
    await request('PATCH', `/v1/tickets/${t.id}`, { isArchived: true });

    expect(await listTickets()).toHaveLength(0);
    const all = await request<Ticket[]>('GET', `/v1/projects/${project.id}/tickets?includeArchived=true`);
    expect(all.body).toHaveLength(1);
  });

  it('labels du ticket remplacés via PATCH', async () => {
    const label = (
      await request<Label>('POST', `/v1/projects/${project.id}/labels`, {
        slug: 'ux',
        name: 'UX',
        color: '#0ea5e9',
      })
    ).body;
    const t = await createTicket({ name: 'T', labelIds: [label.id] });
    expect(t.labelIds).toEqual([label.id]);

    const cleared = await request<Ticket>('PATCH', `/v1/tickets/${t.id}`, { labelIds: [] });
    expect(cleared.body.labelIds).toEqual([]);
  });
});
