import type { AuthSession, AuthTokens, Session } from '@dashboard/shared';
import type { SessionRow } from '../../data/database/core/core.types.ts';
import type { IssuedTokens } from './auth.helpers.ts';

export const toTokensDto = (t: IssuedTokens): AuthTokens => ({
  sessionId: t.sessionId,
  accessToken: t.accessToken,
  accessTokenExpiresAt: t.accessTokenExpiresAt.toISOString(),
  refreshToken: t.refreshToken,
  refreshTokenExpiresAt: t.refreshTokenExpiresAt.toISOString(),
});

/** Réponse d'un refresh web : les tokens restent dans les cookies. */
export const toAuthSessionDto = (t: IssuedTokens): AuthSession => ({
  sessionId: t.sessionId,
  accessTokenExpiresAt: t.accessTokenExpiresAt.toISOString(),
  refreshTokenExpiresAt: t.refreshTokenExpiresAt.toISOString(),
});

export const toSessionDto = (s: SessionRow, currentId: string): Session => ({
  id: s.id,
  platform: s.platform,
  deviceName: s.deviceName,
  createdAt: s.createdAt.toISOString(),
  lastUsedAt: s.lastUsedAt?.toISOString() ?? null,
  expiresAt: s.expiresAt.toISOString(),
  current: s.id === currentId,
});
