import { healthRoute, listLanguagesRoute } from '@dashboard/shared';
import { listLanguages } from '../../data/database/core/core.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { createRouter } from '../../lib/router.ts';

export const coreRoutes = ({ db }: Deps) =>
  createRouter()
    .openapi(healthRoute, (c) => c.json({ status: 'ok' as const }, 200))
    .openapi(listLanguagesRoute, async (c) => c.json(await listLanguages(db), 200));
