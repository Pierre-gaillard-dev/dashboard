import type { StatusCategory } from '@dashboard/shared';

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
