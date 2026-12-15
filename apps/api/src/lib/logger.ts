import { pino, type Logger } from 'pino';
import type { Config } from '../config.ts';

export type { Logger };

export const createLogger = (config: Pick<Config, 'env' | 'logLevel'>): Logger =>
  pino({
    level: config.env === 'test' ? 'silent' : config.logLevel,
    ...(config.env === 'development' ? { transport: { target: 'pino-pretty' } } : {}),
  });
