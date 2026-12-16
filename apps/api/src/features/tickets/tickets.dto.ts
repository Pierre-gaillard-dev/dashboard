import type { Ticket } from '@dashboard/shared';
import type { TicketRecord } from '../../data/database/tickets/tickets.types.ts';

export const toTicketDto = (t: TicketRecord): Ticket => ({
  id: t.id,
  projectId: t.projectId,
  parentId: t.parentId,
  statusId: t.statusId,
  name: t.name,
  body: t.body,
  priority: t.priority,
  position: t.position,
  startDate: t.startDate?.toISOString() ?? null,
  endDate: t.endDate?.toISOString() ?? null,
  isArchived: t.isArchived,
  labelIds: t.labelIds,
  createdAt: t.createdAt.toISOString(),
  updatedAt: t.updatedAt.toISOString(),
});
