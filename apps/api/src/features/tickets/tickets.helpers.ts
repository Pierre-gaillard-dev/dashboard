import { ATTACHMENT_RETENTION_HOURS, type StatusCategory } from '@dashboard/shared';
import type { AttachmentsConfig } from '../../config.ts';
import { purgeRemovedAttachments } from '../../data/database/tickets/tickets.mutations.ts';
import {
  findLabelIdsOutsideProject,
  findStatus,
  findTicket,
  listAttachmentStorageKeys,
} from '../../data/database/tickets/tickets.queries.ts';
import { deleteAttachmentFile, sweepAttachmentFiles } from '../../data/files/attachments.files.ts';
import type { Deps } from '../../lib/deps.ts';
import { unprocessable } from '../../lib/errors.ts';

type Db = Deps['db'];

/* ───────────── Dates ───────────── */

export interface TicketDates {
  startDate: Date | null;
  endDate: Date | null;
}

/**
 * Dates d'un ticket après un changement de statut (docs/database/tickets.md) :
 * - vers in_progress : startDate = now si elle est vide ;
 * - vers done (depuis un autre type de statut) : endDate = now ;
 * - depuis done vers todo / in_progress : endDate effacée.
 * `from` vaut null à la création du ticket.
 */
export const nextStatusDates = (
  from: StatusCategory | null,
  to: StatusCategory,
  current: TicketDates,
  now: Date,
): TicketDates => {
  let { startDate, endDate } = current;
  if (to === 'in_progress' && startDate === null) startDate = now;
  if (to === 'done' && from !== 'done') endDate = now;
  if (to !== 'done' && from === 'done') endDate = null;
  return { startDate, endDate };
};

/* ───────────── Vérifications ───────────── */

export const requireStatus = async (db: Db, statusId: string) => {
  const status = await findStatus(db, statusId);
  if (!status) throw unprocessable('UNKNOWN_STATUS', 'Statut inconnu');
  return status;
};

export const assertLabelsInProject = async (db: Db, projectId: string, labelIds: readonly string[]) => {
  const outside = await findLabelIdsOutsideProject(db, projectId, labelIds);
  if (outside.length > 0) {
    throw unprocessable('UNKNOWN_LABEL', `Labels inconnus dans ce projet : ${outside.join(', ')}`);
  }
};

/** Le parent doit exister dans le même projet. */
export const assertParentInProject = async (db: Db, projectId: string, parentId: string) => {
  const parent = await findTicket(db, parentId);
  if (parent?.projectId !== projectId) {
    throw unprocessable('INVALID_PARENT', 'Le ticket parent doit exister dans le même projet');
  }
};

/* ───────────── Pièces jointes ───────────── */

const HOUR_MS = 60 * 60 * 1000;

/** Place du nom et du type en base. */
const FILE_TEXT_MAX = 255;

/** Une pièce jointe retirée après cette date peut encore être remise. */
export const attachmentRestoreLimit = (now: Date): Date =>
  new Date(now.getTime() - ATTACHMENT_RETENTION_HOURS * HOUR_MS);

/**
 * Nom de fichier gardé en base : sans dossier ni caractère de contrôle, et borné à sa colonne
 * en gardant l'extension. Le fichier n'est jamais rangé sous ce nom (`storage_key`).
 */
export const attachmentFileName = (raw: string): string => {
  const base = raw.split(/[\\/]/).pop() ?? '';
  // eslint-disable-next-line no-control-regex
  const name = base.replace(/[\u0000-\u001f\u007f]/g, '').trim();
  if (name === '' || name === '.' || name === '..') return 'fichier';
  if (name.length <= FILE_TEXT_MAX) return name;
  const dot = name.lastIndexOf('.');
  const extension = dot > 0 && name.length - dot <= 16 ? name.slice(dot) : '';
  return name.slice(0, FILE_TEXT_MAX - extension.length) + extension;
};

const MIME_PATTERN = /^[a-z0-9][a-z0-9!#$&^_.+-]*\/[a-z0-9][a-z0-9!#$&^_.+-]*$/;

/** Type du fichier annoncé par le client, sans ses paramètres. Inconnu ou mal formé : un flux d'octets. */
export const attachmentMimeType = (raw: string): string => {
  const type = (raw.split(';')[0] ?? '').trim().toLowerCase();
  return type.length <= FILE_TEXT_MAX && MIME_PATTERN.test(type) ? type : 'application/octet-stream';
};

/** En-tête `Content-Disposition` d'un téléchargement : un nom ASCII de secours, et le vrai nom en UTF-8. */
export const attachmentDisposition = (fileName: string): string => {
  const ascii = fileName.replace(/[^\x20-\x7e]/g, '_').replace(/["\\]/g, '_');
  const encoded = encodeURIComponent(fileName).replace(
    /['()*]/g,
    (char) => `%${char.charCodeAt(0).toString(16).toUpperCase()}`,
  );
  return `attachment; filename="${ascii}"; filename*=UTF-8''${encoded}`;
};

/** Un fichier sans ligne plus récent que ce délai est laissé : son envoi est peut-être en cours. */
const SWEEP_GRACE_MS = HOUR_MS;

/**
 * Ménage des pièces jointes : efface celles qui sont retirées depuis plus de
 * `ATTACHMENT_RETENTION_HOURS`, puis les fichiers que plus aucune ligne ne désigne
 * (ticket ou projet effacé). Renvoie le nombre de fichiers effacés.
 */
export const purgeAttachments = async (
  db: Db,
  attachments: AttachmentsConfig,
  now: Date,
): Promise<number> => {
  const purged = await purgeRemovedAttachments(db, attachmentRestoreLimit(now));
  for (const key of purged) await deleteAttachmentFile(attachments.dir, key);
  const known = new Set(await listAttachmentStorageKeys(db));
  const swept = await sweepAttachmentFiles(attachments.dir, known, new Date(now.getTime() - SWEEP_GRACE_MS));
  return purged.length + swept;
};
