import type { StatusCategory } from '@dashboard/shared';
import {
  findLabelIdsOutsideProject,
  findStatus,
  findTicket,
} from '../../data/database/tickets/tickets.queries.ts';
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
