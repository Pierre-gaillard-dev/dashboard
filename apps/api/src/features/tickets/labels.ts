import { createLabelRoute, deleteLabelRoute, listLabelsRoute, updateLabelRoute } from '@dashboard/shared';
import { projectExists } from '../../data/database/projects/projects.ts';
import { createLabel, deleteLabel, listLabels, updateLabel } from '../../data/database/tickets/labels.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';

export const labelsRoutes = ({ db }: Deps) =>
  createRouter()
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
    });
