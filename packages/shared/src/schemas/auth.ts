import { z } from '@hono/zod-openapi';
import { DateTimeSchema, UuidSchema } from './common.ts';

export const SESSION_PLATFORMS = ['web', 'android', 'ubuntu'] as const;
export const SessionPlatformSchema = z.enum(SESSION_PLATFORMS).openapi('SessionPlatform');

/** Plateformes natives : elles échangent un ID token Google et reçoivent les tokens dans le corps. */
export const NativePlatformSchema = z.enum(['android', 'ubuntu']).openapi('NativePlatform');

export const GoogleCallbackQuerySchema = z.object({
  code: z
    .string()
    .min(1)
    .openapi({ param: { name: 'code', in: 'query' } }),
  state: z
    .string()
    .min(1)
    .openapi({ param: { name: 'state', in: 'query' } }),
});

export const GoogleTokenExchangeSchema = z
  .object({
    idToken: z.string().min(1).openapi({ description: 'ID token Google obtenu par l’app native' }),
    platform: NativePlatformSchema,
    deviceName: z.string().trim().min(1).max(255).optional().openapi({ example: 'Pixel 9' }),
  })
  .openapi('GoogleTokenExchange');

/** Web : le refresh token est lu dans le cookie. Natif : il est envoyé dans le corps. */
export const RefreshRequestSchema = z
  .object({
    refreshToken: z.string().min(1).optional(),
  })
  .openapi('RefreshRequest');

/** Tokens renvoyés aux apps natives (le web les reçoit en cookies HttpOnly). */
export const AuthTokensSchema = z
  .object({
    sessionId: UuidSchema,
    accessToken: z.string(),
    accessTokenExpiresAt: DateTimeSchema,
    refreshToken: z.string(),
    refreshTokenExpiresAt: DateTimeSchema,
  })
  .openapi('AuthTokens');

/** Réponse web de /auth/refresh : les tokens sont dans les cookies. */
export const AuthSessionSchema = z
  .object({
    sessionId: UuidSchema,
    accessTokenExpiresAt: DateTimeSchema,
    refreshTokenExpiresAt: DateTimeSchema,
  })
  .openapi('AuthSession');

export const RefreshResponseSchema = z
  .union([AuthTokensSchema, AuthSessionSchema])
  .openapi('RefreshResponse');

export const MeSchema = z
  .object({
    email: z.email(),
    name: z.string().nullable().openapi({
      description:
        'Prénom du compte Google, à défaut son nom complet, lu à la connexion. Absent si Google ne l’a pas donné',
      example: 'Ada',
    }),
    sessionId: UuidSchema,
  })
  .openapi('Me');

export const SessionSchema = z
  .object({
    id: UuidSchema,
    platform: SessionPlatformSchema,
    deviceName: z.string().nullable(),
    createdAt: DateTimeSchema,
    lastUsedAt: DateTimeSchema.nullable(),
    expiresAt: DateTimeSchema,
    current: z.boolean().openapi({ description: 'Session de la requête en cours' }),
  })
  .openapi('Session');

export type SessionPlatform = z.infer<typeof SessionPlatformSchema>;
export type NativePlatform = z.infer<typeof NativePlatformSchema>;
export type GoogleTokenExchange = z.infer<typeof GoogleTokenExchangeSchema>;
export type AuthTokens = z.infer<typeof AuthTokensSchema>;
export type AuthSession = z.infer<typeof AuthSessionSchema>;
export type Me = z.infer<typeof MeSchema>;
export type Session = z.infer<typeof SessionSchema>;
