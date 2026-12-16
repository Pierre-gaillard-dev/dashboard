import {
  createLabelRoute,
  createStatusRoute,
  createTicketRoute,
  deleteLabelRoute,
  deleteStatusRoute,
  deleteTicketRoute,
  getTicketRoute,
  listLabelsRoute,
  listStatusesRoute,
  listTicketsRoute,
  moveTicketRoute,
  updateLabelRoute,
  updateStatusRoute,
  updateTicketRoute,
} from '@dashboard/shared';
import { projectExists } from '../../data/database/projects/projects.queries.ts';
import {
  createLabel,
  createStatus,
  createTicket,
  deleteLabel,
  deleteStatus,
  deleteTicket,
  moveTicket,
  updateLabel,
  updateStatus,
  updateTicket,
} from '../../data/database/tickets/tickets.mutations.ts';
import {
  findFirstStatusOfCategory,
  findTicket,
  isSelfOrDescendant,
  listLabels,
  listStatuses,
  listTickets,
} from '../../data/database/tickets/tickets.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound, unprocessable } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { toTicketDto } from './tickets.dto.ts';
import {
  assertLabelsInProject,
  assertParentInProject,
  nextStatusDates,
  requireStatus,
} from './tickets.helpers.ts';

export const ticketsRoutes = ({ db }: Deps) =>
  createRouter()
    /* ───────────── Statuts ───────────── */

    .openapi(listStatusesRoute, async (c) => c.json(await listStatuses(db), 200))

    .openapi(createStatusRoute, async (c) => c.json(await createStatus(db, c.req.valid('json')), 201))

    .openapi(updateStatusRoute, async (c) => {
      const row = await updateStatus(db, c.req.valid('param').id, c.req.valid('json'));
      if (!row) throw notFound('Statut');
      return c.json(row, 200);
    })

    .openapi(deleteStatusRoute, async (c) => {
      if (!(await deleteStatus(db, c.req.valid('param').id))) throw notFound('Statut');
      return c.body(null, 204);
    })

    /* ───────────── Labels ───────────── */

    .openapi(listLabelsRoute, async (c) => {
      const { projectId } = c.req.valid('param');
      if (!(await projectExists(db, projectId))) throw notFound('Projet');
      return c.json(await listLabels(db, projectId), 200);
    })

    .openapi(createLabelRoute, async (c) => {
      const { projectId } = c.req.valid('param');
      if (!(await projectExists(db, projectId))) throw notFound('Projet');
      return c.json(await createLabel(db, projectId, c.req.valid('json')), 201);
    })

    .openapi(updateLabelRoute, async (c) => {
      const row = await updateLabel(db, c.req.valid('param').id, c.req.valid('json'));
      if (!row) throw notFound('Label');
      return c.json(row, 200);
    })

    .openapi(deleteLabelRoute, async (c) => {
      if (!(await deleteLabel(db, c.req.valid('param').id))) throw notFound('Label');
      return c.body(null, 204);
    })

    /* ───────────── Tickets ───────────── */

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
