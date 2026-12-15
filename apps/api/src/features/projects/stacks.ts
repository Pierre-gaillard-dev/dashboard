import { createStackRoute, deleteStackRoute, listStacksRoute, updateStackRoute } from '@dashboard/shared';
import { createStack, deleteStack, listStacks, updateStack } from '../../data/database/projects/stacks.ts';
import type { Deps } from '../../lib/deps.ts';
import { notFound } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';

export const stacksRoutes = ({ db }: Deps) =>
  createRouter()
    .openapi(listStacksRoute, async (c) => c.json(await listStacks(db), 200))
    .openapi(createStackRoute, async (c) => c.json(await createStack(db, c.req.valid('json')), 201))
    .openapi(updateStackRoute, async (c) => {
      const row = await updateStack(db, c.req.valid('param').id, c.req.valid('json'));
      if (!row) throw notFound('Stack');
      return c.json(row, 200);
    })
    .openapi(deleteStackRoute, async (c) => {
      if (!(await deleteStack(db, c.req.valid('param').id))) throw notFound('Stack');
      return c.body(null, 204);
    });
