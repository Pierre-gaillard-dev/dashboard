import { existsSync, readdirSync, utimesSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import type { ApiError, Attachment, Project, Ticket } from '@dashboard/shared';
import { beforeEach, describe, expect, it } from 'vitest';
import { purgeAttachments } from '../src/features/tickets/tickets.helpers.ts';
import { setupTestApp } from './helpers.ts';

const { app, db, config, session, request } = setupTestApp();
const { dir, maxBytes } = config.attachments;

const HOUR_MS = 60 * 60 * 1000;
const PNG = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3, 4]);

let project: Project;
let ticket: Ticket;

/** Envoi `multipart/form-data` d'un fichier sur un ticket. */
const upload = async <T = Attachment>(ticketId: string, file: File | null, auth = true) => {
  const form = new FormData();
  if (file) form.append('file', file);
  const res = await app.request(`/v1/tickets/${ticketId}/attachments`, {
    method: 'POST',
    headers: auth ? { authorization: `Bearer ${session.accessToken}` } : {},
    body: form,
  });
  return { status: res.status, body: (await res.json()) as T };
};

const png = (name = 'maquette.png') => new File([PNG], name, { type: 'image/png' });

const content = (id: string) =>
  app.request(`/v1/attachments/${id}/content`, {
    headers: { authorization: `Bearer ${session.accessToken}` },
  });

const list = async (ticketId = ticket.id) =>
  (await request<Attachment[]>('GET', `/v1/tickets/${ticketId}/attachments`)).body;

/** Les fichiers présents sur le disque, par leur clé de stockage. */
const filesOnDisk = () =>
  existsSync(dir)
    ? readdirSync(dir).flatMap((folder) => readdirSync(join(dir, folder)).map((name) => `${folder}/${name}`))
    : [];

/** Vieillit un fichier du disque : le ménage laisse ceux qui viennent d'être écrits. */
const age = (key: string, hours: number) => {
  const then = new Date(Date.now() - hours * HOUR_MS);
  utimesSync(join(dir, key), then, then);
};

beforeEach(async () => {
  // Le dossier est celui de tout le fichier de tests : on repart sans les fichiers du test d'avant.
  await purgeAttachments(db, config.attachments, new Date(Date.now() + 48 * HOUR_MS));
  project = (await request<Project>('POST', '/v1/projects', { name: 'Kanban' })).body;
  ticket = (await request<Ticket>('POST', `/v1/projects/${project.id}/tickets`, { name: 'Maquette' })).body;
});

describe('joindre un fichier', () => {
  it('garde le fichier, son nom, son type et son poids', async () => {
    const { status, body } = await upload(ticket.id, png());
    expect(status).toBe(201);
    expect(body).toMatchObject({
      ticketId: ticket.id,
      fileName: 'maquette.png',
      mimeType: 'image/png',
      sizeBytes: PNG.byteLength,
    });
    expect(await list()).toEqual([body]);
    expect(filesOnDisk()).toEqual([`${body.id.slice(0, 2)}/${body.id}`]);
  });

  it('liste les fichiers du plus ancien au plus récent', async () => {
    const first = (await upload(ticket.id, png('un.png'))).body;
    const second = (await upload(ticket.id, png('deux.png'))).body;
    expect((await list()).map((a) => a.id)).toEqual([first.id, second.id]);
  });

  it('nettoie le nom et le type annoncés', async () => {
    const odd = new File([PNG], '../../etc/pass\u0000wd', { type: 'Text/Plain; charset=utf-8' });
    const { body } = await upload(ticket.id, odd);
    expect(body.fileName).toBe('passwd');
    expect(body.mimeType).toBe('text/plain');

    const long = await upload(ticket.id, new File([PNG], `${'a'.repeat(300)}.pdf`, { type: 'pas un type' }));
    expect(long.body.fileName).toHaveLength(255);
    expect(long.body.fileName.endsWith('.pdf')).toBe(true);
    expect(long.body.mimeType).toBe('application/octet-stream');
  });

  it('refuse un fichier trop lourd, à la lecture comme après', async () => {
    const heavy = await upload<ApiError>(ticket.id, new File([new Uint8Array(maxBytes + 1)], 'lourd.bin'));
    expect(heavy.status).toBe(413);
    expect(heavy.body.error.code).toBe('ATTACHMENT_TOO_LARGE');

    // Bien au-delà de la limite : l'envoi est coupé avant d'être lu en entier.
    const huge = await upload<ApiError>(
      ticket.id,
      new File([new Uint8Array(maxBytes + 256 * 1024)], 'enorme.bin'),
    );
    expect(huge.status).toBe(413);
    expect(huge.body.error.code).toBe('ATTACHMENT_TOO_LARGE');

    const exact = await upload(ticket.id, new File([new Uint8Array(maxBytes).fill(1)], 'juste.bin'));
    expect(exact.status).toBe(201);
    expect((await list()).map((a) => a.fileName)).toEqual(['juste.bin']);
  });

  it('refuse un fichier vide, un envoi sans fichier et un ticket inconnu', async () => {
    const empty = await upload<ApiError>(ticket.id, new File([], 'vide.txt'));
    expect(empty.status).toBe(422);
    expect(empty.body.error.code).toBe('EMPTY_ATTACHMENT');

    const none = await upload<ApiError>(ticket.id, null);
    expect(none.status).toBe(400);
    expect(none.body.error.code).toBe('VALIDATION_ERROR');

    const json = await request<ApiError>('POST', `/v1/tickets/${ticket.id}/attachments`, { file: 'texte' });
    expect(json.status).toBe(415);
    expect(json.body.error.code).toBe('UNSUPPORTED_MEDIA_TYPE');

    const unknown = await upload<ApiError>('00000000-0000-4000-8000-000000000000', png());
    expect(unknown.status).toBe(404);
    expect(filesOnDisk()).toEqual([]);
  });

  it('exige une session', async () => {
    expect((await upload<ApiError>(ticket.id, png(), false)).status).toBe(401);
    const { body } = await upload(ticket.id, png());
    expect((await app.request(`/v1/attachments/${body.id}/content`)).status).toBe(401);
  });
});

describe('lire un fichier', () => {
  it('le rend tel quel, comme un téléchargement', async () => {
    const { body } = await upload(ticket.id, png('été "final".png'));
    const res = await content(body.id);
    expect(res.status).toBe(200);
    expect(new Uint8Array(await res.arrayBuffer())).toEqual(PNG);
    expect(res.headers.get('content-type')).toBe('image/png');
    expect(res.headers.get('content-length')).toBe(String(PNG.byteLength));
    expect(res.headers.get('content-disposition')).toBe(
      `attachment; filename="_t_ _final_.png"; filename*=UTF-8''%C3%A9t%C3%A9%20%22final%22.png`,
    );
    expect(res.headers.get('x-content-type-options')).toBe('nosniff');
  });

  it('répond 404 pour une pièce jointe inconnue', async () => {
    expect((await content('00000000-0000-4000-8000-000000000000')).status).toBe(404);
  });
});

describe('retirer et remettre', () => {
  it('retire un fichier du ticket sans l’effacer, puis le remet', async () => {
    const { body } = await upload(ticket.id, png());

    expect((await request('DELETE', `/v1/attachments/${body.id}`)).status).toBe(204);
    expect(await list()).toEqual([]);
    expect((await content(body.id)).status).toBe(404);
    expect(filesOnDisk()).toHaveLength(1);
    // Déjà retiré : il n'y a plus rien à retirer.
    expect((await request('DELETE', `/v1/attachments/${body.id}`)).status).toBe(404);

    const restored = await request<Attachment>('POST', `/v1/attachments/${body.id}/restore`);
    expect(restored.status).toBe(200);
    expect(restored.body).toEqual(body);
    expect(await list()).toEqual([body]);
    expect((await content(body.id)).status).toBe(200);
    // Rien à remettre pour un fichier qui est sur son ticket.
    expect((await request('POST', `/v1/attachments/${body.id}/restore`)).status).toBe(404);
  });

  it('efface pour de bon un fichier retiré depuis plus d’un jour', async () => {
    const kept = (await upload(ticket.id, png('garde.png'))).body;
    const removed = (await upload(ticket.id, png('retire.png'))).body;
    await request('DELETE', `/v1/attachments/${removed.id}`);

    // Dans le délai : rien ne bouge.
    expect(await purgeAttachments(db, config.attachments, new Date(Date.now() + 23 * HOUR_MS))).toBe(0);
    expect(filesOnDisk()).toHaveLength(2);

    expect(await purgeAttachments(db, config.attachments, new Date(Date.now() + 25 * HOUR_MS))).toBe(1);
    expect(filesOnDisk()).toEqual([`${kept.id.slice(0, 2)}/${kept.id}`]);
    expect((await request('POST', `/v1/attachments/${removed.id}/restore`)).status).toBe(404);
    expect(await list()).toEqual([kept]);
  });

  it('efface les fichiers d’un ticket supprimé, pas ceux qui viennent d’arriver', async () => {
    const { body } = await upload(ticket.id, png());
    const key = `${body.id.slice(0, 2)}/${body.id}`;
    expect((await request('DELETE', `/v1/tickets/${ticket.id}`)).status).toBe(204);
    expect((await content(body.id)).status).toBe(404);

    // Un fichier sans ligne, tout juste écrit : un envoi est peut-être en cours.
    expect(await purgeAttachments(db, config.attachments, new Date())).toBe(0);
    expect(filesOnDisk()).toEqual([key]);

    age(key, 2);
    writeFileSync(join(dir, `${key}.part`), PNG);
    age(`${key}.part`, 2);
    expect(await purgeAttachments(db, config.attachments, new Date())).toBe(2);
    expect(filesOnDisk()).toEqual([]);
  });
});
