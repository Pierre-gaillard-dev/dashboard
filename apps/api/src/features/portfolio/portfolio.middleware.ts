import { createHash, timingSafeEqual } from 'node:crypto';
import { API_KEY_HEADER } from '@dashboard/shared';
import { defineMiddleware } from 'hono/handler';
import type { Deps } from '../../lib/deps.ts';
import { AppError, unauthenticated } from '../../lib/errors.ts';
import type { AppEnv } from '../../lib/router.ts';

const digest = (value: string) => createHash('sha256').update(value).digest();

/** Comparaison en temps constant (les empreintes ont toujours la même longueur). */
const sameKey = (given: string, expected: string) => timingSafeEqual(digest(given), digest(expected));

/** Protège les routes du portfolio avec sa clé `X-API-Key` (PORTFOLIO_API_KEY). */
export const requirePortfolioKey = ({ config }: Deps) =>
  defineMiddleware<AppEnv>(async (c, next) => {
    const expected = config.external.portfolioApiKey;
    if (expected === null) {
      throw new AppError(503, 'PORTFOLIO_NOT_CONFIGURED', 'Accès du portfolio non configuré');
    }
    const given = c.req.header(API_KEY_HEADER);
    if (!given || !sameKey(given, expected)) {
      throw unauthenticated('INVALID_API_KEY', 'Clé X-API-Key absente ou invalide');
    }
    await next();
  });
