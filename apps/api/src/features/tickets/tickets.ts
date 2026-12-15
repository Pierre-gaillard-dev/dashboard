import {
  createTicketRoute,
  deleteTicketRoute,
  getTicketRoute,
  listTicketsRoute,
  moveTicketRoute,
  type Ticket,
  updateTicketRoute,
} from '@dashboard/shared';
import { projectExists } from '../../data/database/projects/projects.ts';
import { findLabelIdsOutsideProject } from '../../data/database/tickets/labels.ts';
import { findFirstStatusOfCategory, findStatus } from '../../data/database/tickets/statuses.ts';
import {
  createTicket,
  deleteTicket,
  findTicket,
  isSelfOrDescendant,
  listTickets,
  moveTicket,
  type TicketRecord,
  updateTicket,
} from '../../data/database/tickets/tickets.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound, unprocessable } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { nextStatusDates } from './status-dates.ts';

type Db = Deps['db'];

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

const requireStatus = async (db: Db, statusId: string) => {
  const status = await findStatus(db, statusId);
  if (!status) throw unprocessable('UNKNOWN_STATUS', 'Statut inconnu');
  return status;
};

const assertLabelsInProject = async (db: Db, projectId: string, labelIds: readonly string[]) => {
  const outside = await findLabelIdsOutsideProject(db, projectId, labelIds);
  if (outside.length > 0) {
    throw unprocessable('UNKNOWN_LABEL', `Labels inconnus dans ce projet : ${outside.join(', ')}`);
  }
};

/** Le parent doit exister dans le même projet. */
const assertParentInProject = async (db: Db, projectId: string, parentId: string) => {
  const parent = await findTicket(db, parentId);
  if (parent?.projectId !== projectId) {
    throw unprocessable('INVALID_PARENT', 'Le ticket parent doit exister dans le même projet');
  }
};

export const ticketsRoutes = ({ db }: Deps) =>
  createRouter()
    .openapi(listTicketsRoute, async (c) => {
      const { projectId } = c.req.valid('param');
      if (!(await projectExists(db, projectId))) throw notFound('Projet');
      const includeArchived = c.req.valid('query').includeArchived === 'true';
      return c.json((await listTickets(db, projectId, { includeArchived })).map(toTicketDto), 200);
    })

    .openapi(createTicketRoute, async (c) => {
      const { projectId } = c.req.valid('param');
      const { labelIds = [], statusId, parentId = null, ...values } = c.req.valid('json');
      if (!(await projectExists(db, projectId))) throw notFound('Projet');

      const status = statusId
        ? await requireStatus(db, statusId)
        : await findFirstStatusOfCategory(db, 'todo');
      if (!status) throw unprocessable('NO_DEFAULT_STATUS', 'Aucun statut de catégorie todo n’existe');
      if (parentId) await assertParentInProject(db, projectId, parentId);
      await assertLabelsInProject(db, projectId, labelIds);

      const dates = nextStatusDates(null, status.category, { startDate: null, endDate: null }, new Date());
      const ticket = await createTicket(
        db,
        { ...values, ...dates, projectId, parentId, statusId: status.id },
        labelIds,
      );
      return c.json(toTicketDto(ticket), 201);
    })

    .openapi(getTicketRoute, async (c) => {
      const ticket = await findTicket(db, c.req.valid('param').id);
      if (!ticket) throw notFound('Ticket');
      return c.json(toTicketDto(ticket), 200);
    })

    .openapi(updateTicketRoute, async (c) => {
      const { id } = c.req.valid('param');
      const { labelIds, ...values } = c.req.valid('json');
      const current = await findTicket(db, id);
      if (!current) throw notFound('Ticket');
      if (labelIds) await assertLabelsInProject(db, current.projectId, labelIds);

      const ticket = await updateTicket(db, id, values, labelIds);
      if (!ticket) throw notFound('Ticket');
      return c.json(toTicketDto(ticket), 200);
    })

    .openapi(deleteTicketRoute, async (c) => {
      if (!(await deleteTicket(db, c.req.valid('param').id))) throw notFound('Ticket');
      return c.body(null, 204);
    })

    .openapi(moveTicketRoute, async (c) => {
      const { id } = c.req.valid('param');
      const move = c.req.valid('json');
      const current = await findTicket(db, id);
      if (!current) throw notFound('Ticket');

      const parentId = move.parentId === undefined ? current.parentId : move.parentId;
      if (parentId !== null && parentId !== current.parentId) {
        await assertParentInProject(db, current.projectId, parentId);
        if (await isSelfOrDescendant(db, current.id, parentId)) {
          throw unprocessable('INVALID_PARENT', 'Un ticket ne peut pas devenir le descendant de lui-même');
        }
      }

      const fromStatus = await requireStatus(db, current.statusId);
      const toStatus = move.statusId ? await requireStatus(db, move.statusId) : fromStatus;
      const dates = nextStatusDates(fromStatus.category, toStatus.category, current, new Date());

      const ticket = await moveTicket(db, current, {
        statusId: toStatus.id,
        parentId,
        position: move.position,
        ...dates,
      });
      if (!ticket) throw notFound('Ticket');
      return c.json(toTicketDto(ticket), 200);
    });
