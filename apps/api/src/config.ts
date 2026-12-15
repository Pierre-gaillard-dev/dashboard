import { z } from 'zod';

const EnvSchema = z.object({
  NODE_ENV: z.enum(['development', 'production', 'test']).default('development'),
  PORT: z.coerce.number().int().min(1).max(65535).default(3000),
  LOG_LEVEL: z.enum(['fatal', 'error', 'warn', 'info', 'debug', 'trace', 'silent']).default('info'),
  DATABASE_URL: z.url(),
  DEFAULT_LANGUAGE: z.string().min(2).default('fr'),
  API_DOCS_ENABLED: z.stringbool().optional(),
});

export interface Config {
  env: 'development' | 'production' | 'test';
  port: number;
  logLevel: z.infer<typeof EnvSchema>['LOG_LEVEL'];
  databaseUrl: string;
  defaultLanguage: string;
  /** Documentation interactive (/docs, /openapi.json). Par défaut : activée hors production. */
  apiDocsEnabled: boolean;
}

/** Lit et valide la configuration. Lève une erreur lisible si une variable est invalide. */
export const loadConfig = (env: NodeJS.ProcessEnv = process.env): Config => {
  const result = EnvSchema.safeParse(env);
  if (!result.success) {
    const details = result.error.issues.map((i) => `  - ${i.path.join('.')}: ${i.message}`).join('\n');
    throw new Error(`Configuration invalide :\n${details}`);
  }
  const e = result.data;
  return {
    env: e.NODE_ENV,
    port: e.PORT,
    logLevel: e.LOG_LEVEL,
    databaseUrl: e.DATABASE_URL,
    defaultLanguage: e.DEFAULT_LANGUAGE,
    apiDocsEnabled: e.API_DOCS_ENABLED ?? e.NODE_ENV !== 'production',
  };
};
