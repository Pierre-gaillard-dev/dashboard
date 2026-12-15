import {
  createStatusRoute,
  deleteStatusRoute,
  listStatusesRoute,
  updateStatusRoute,
} from '@dashboard/shared';
import {
  createStatus,
  deleteStatus,
  listStatuses,
  updateStatus,
} from '../../data/database/tickets/statuses.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';

export const statusesRoutes = ({ db }: Deps) =>
  createRouter()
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
    });
