import type { Config } from '../config.ts';
import type { Database } from '../data/database/client.ts';
import type { GoogleAuth } from './auth/google.ts';
import type { Logger } from './logger.ts';

/** Dépendances injectées dans l'app et dans chaque feature. */
export interface Deps {
  config: Config;
  db: Database;
  logger: Logger;
  google: GoogleAuth;
}
