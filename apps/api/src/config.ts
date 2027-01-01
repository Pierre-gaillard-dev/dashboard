import { resolve } from 'node:path';
import { z } from 'zod';

const commaList = z
  .string()
  .optional()
  .transform((value) =>
    (value ?? '')
      .split(',')
      .map((item) => item.trim())
      .filter(Boolean),
  );

const EnvSchema = z
  .object({
    NODE_ENV: z.enum(['development', 'production', 'test']).default('development'),
    PORT: z.coerce.number().int().min(1).max(65535).default(3000),
    LOG_LEVEL: z.enum(['fatal', 'error', 'warn', 'info', 'debug', 'trace', 'silent']).default('info'),
    DATABASE_URL: z.url(),
    DEFAULT_LANGUAGE: z.string().min(2).default('fr'),
    API_DOCS_ENABLED: z.stringbool().optional(),

    // Authentification
    OWNER_EMAIL: z.email(),
    JWT_SECRET: z.string().min(32, 'JWT_SECRET doit faire au moins 32 caractères'),
    ACCESS_TOKEN_TTL_SECONDS: z.coerce.number().int().min(60).default(900),
    REFRESH_TOKEN_TTL_DAYS: z.coerce.number().int().min(1).default(30),
    AUTH_SUCCESS_REDIRECT: z.string().min(1).default('/v1/auth/me'),
    GOOGLE_CLIENT_ID: z.string().min(1).optional(),
    GOOGLE_CLIENT_SECRET: z.string().min(1).optional(),
    GOOGLE_REDIRECT_URI: z.url().optional(),
    GOOGLE_NATIVE_CLIENT_IDS: commaList,

    // Projets externes
    PORTFOLIO_API_KEY: z.string().min(32, 'PORTFOLIO_API_KEY doit faire au moins 32 caractères').optional(),

    // Pièces jointes
    ATTACHMENTS_DIR: z.string().min(1).default('storage/attachments'),
    ATTACHMENT_MAX_BYTES: z.coerce
      .number()
      .int()
      .min(1)
      .default(20 * 1024 * 1024),
  })
  .superRefine((env, ctx) => {
    // Le client web est activé dès que l'ID ou le secret est renseigné : il faut alors les trois.
    const enabled = env.GOOGLE_CLIENT_ID !== undefined || env.GOOGLE_CLIENT_SECRET !== undefined;
    const complete = [env.GOOGLE_CLIENT_ID, env.GOOGLE_CLIENT_SECRET, env.GOOGLE_REDIRECT_URI].every(
      (value) => value !== undefined,
    );
    if (enabled && !complete) {
      ctx.addIssue({
        code: 'custom',
        path: ['GOOGLE_CLIENT_ID'],
        message: 'GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET et GOOGLE_REDIRECT_URI vont ensemble',
      });
    }
    if (env.NODE_ENV === 'production' && !enabled) {
      ctx.addIssue({ code: 'custom', path: ['GOOGLE_CLIENT_ID'], message: 'obligatoire en production' });
    }
  });

export interface GoogleWebClientConfig {
  clientId: string;
  clientSecret: string;
  redirectUri: string;
}

export interface AuthConfig {
  ownerEmail: string;
  jwtSecret: string;
  accessTokenTtlSeconds: number;
  refreshTokenTtlDays: number;
  /** Où rediriger le navigateur après la connexion Google. */
  successRedirect: string;
  /** Cookies `Secure` (production). */
  cookieSecure: boolean;
  /** Client OAuth « Application Web » : null si la connexion web n'est pas configurée. */
  googleWeb: GoogleWebClientConfig | null;
  /** Client IDs acceptés comme audience des ID tokens (client web + clients Android / desktop). */
  googleAudiences: string[];
}

export interface AttachmentsConfig {
  /** Dossier des fichiers joints, en chemin absolu. */
  dir: string;
  /** Poids maximal d'un fichier joint, en octets. */
  maxBytes: number;
}

export interface Config {
  env: 'development' | 'production' | 'test';
  port: number;
  logLevel: z.infer<typeof EnvSchema>['LOG_LEVEL'];
  databaseUrl: string;
  defaultLanguage: string;
  /** Documentation interactive (/docs, /openapi.json). Par défaut : activée hors production. */
  apiDocsEnabled: boolean;
  auth: AuthConfig;
  /** Clés des projets externes (`X-API-Key`) : null = accès désactivé (503). */
  external: { portfolioApiKey: string | null };
  attachments: AttachmentsConfig;
}

/** Lit et valide la configuration. Lève une erreur lisible si une variable est invalide. */
export const loadConfig = (env: NodeJS.ProcessEnv = process.env): Config => {
  // Une variable vide (`GOOGLE_CLIENT_ID=`) est traitée comme absente.
  const defined = Object.fromEntries(Object.entries(env).filter(([, value]) => value !== ''));
  const result = EnvSchema.safeParse(defined);
  if (!result.success) {
    const details = result.error.issues.map((i) => `  - ${i.path.join('.')}: ${i.message}`).join('\n');
    throw new Error(`Configuration invalide :\n${details}`);
  }
  const e = result.data;
  const googleWeb =
    e.GOOGLE_CLIENT_ID && e.GOOGLE_CLIENT_SECRET && e.GOOGLE_REDIRECT_URI
      ? {
          clientId: e.GOOGLE_CLIENT_ID,
          clientSecret: e.GOOGLE_CLIENT_SECRET,
          redirectUri: e.GOOGLE_REDIRECT_URI,
        }
      : null;
  return {
    env: e.NODE_ENV,
    port: e.PORT,
    logLevel: e.LOG_LEVEL,
    databaseUrl: e.DATABASE_URL,
    defaultLanguage: e.DEFAULT_LANGUAGE,
    apiDocsEnabled: e.API_DOCS_ENABLED ?? e.NODE_ENV !== 'production',
    auth: {
      ownerEmail: e.OWNER_EMAIL.toLowerCase(),
      jwtSecret: e.JWT_SECRET,
      accessTokenTtlSeconds: e.ACCESS_TOKEN_TTL_SECONDS,
      refreshTokenTtlDays: e.REFRESH_TOKEN_TTL_DAYS,
      successRedirect: e.AUTH_SUCCESS_REDIRECT,
      cookieSecure: e.NODE_ENV === 'production',
      googleWeb,
      googleAudiences: [
        ...new Set([...(googleWeb ? [googleWeb.clientId] : []), ...e.GOOGLE_NATIVE_CLIENT_IDS]),
      ],
    },
    external: { portfolioApiKey: e.PORTFOLIO_API_KEY ?? null },
    attachments: { dir: resolve(e.ATTACHMENTS_DIR), maxBytes: e.ATTACHMENT_MAX_BYTES },
  };
};
