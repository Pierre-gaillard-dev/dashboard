import type { SessionPlatform } from '@dashboard/shared';
import type { AuthConfig } from '../../config.ts';
import { createSession, rotateSessionToken } from '../../data/database/core/core.mutations.ts';
import { findActiveSessionByTokenHash } from '../../data/database/core/core.queries.ts';
import { AppError, unauthenticated } from '../../lib/errors.ts';
import type { GoogleIdentity } from '../../lib/auth/google.ts';
import { generateRefreshToken, hashToken, signAccessToken } from '../../lib/auth/tokens.ts';
import type { Deps } from '../../lib/deps.ts';

type Db = Deps['db'];

export interface IssuedTokens {
  sessionId: string;
  accessToken: string;
  accessTokenExpiresAt: Date;
  refreshToken: string;
  refreshTokenExpiresAt: Date;
}

const DAY_MS = 24 * 60 * 60 * 1000;

/** Whitelist : seul l'email du propriétaire, vérifié par Google, est accepté. */
export const assertOwner = (auth: AuthConfig, identity: GoogleIdentity) => {
  if (!identity.emailVerified || identity.email !== auth.ownerEmail) {
    throw new AppError(403, 'ACCOUNT_NOT_ALLOWED', 'Ce compte Google n’est pas autorisé');
  }
};

const issueAccessToken = (auth: AuthConfig, sessionId: string, now: Date) =>
  signAccessToken(auth.jwtSecret, { sessionId, email: auth.ownerEmail }, auth.accessTokenTtlSeconds, now);

/** Ouvre une session (une par appareil) et émet ses tokens. Elle garde le nom du compte Google. */
export const startSession = async (
  db: Db,
  auth: AuthConfig,
  device: { platform: SessionPlatform; deviceName: string | null; accountName: string | null },
  now = new Date(),
): Promise<IssuedTokens> => {
  const refreshToken = generateRefreshToken();
  const refreshTokenExpiresAt = new Date(now.getTime() + auth.refreshTokenTtlDays * DAY_MS);
  const session = await createSession(db, {
    tokenHash: hashToken(refreshToken),
    expiresAt: refreshTokenExpiresAt,
    ...device,
  });
  const access = await issueAccessToken(auth, session.id, now);
  return {
    sessionId: session.id,
    accessToken: access.token,
    accessTokenExpiresAt: access.expiresAt,
    refreshToken,
    refreshTokenExpiresAt,
  };
};

/**
 * Renouvelle les tokens d'une session à partir de son refresh token.
 * Le refresh token est remplacé (rotation) : l'ancien ne fonctionne plus.
 */
export const refreshSession = async (
  db: Db,
  auth: AuthConfig,
  refreshToken: string,
  now = new Date(),
): Promise<IssuedTokens> => {
  const previousHash = hashToken(refreshToken);
  const session = await findActiveSessionByTokenHash(db, previousHash, now);
  if (!session) throw unauthenticated('INVALID_REFRESH_TOKEN', 'Refresh token invalide, expiré ou révoqué');

  const nextToken = generateRefreshToken();
  const refreshTokenExpiresAt = new Date(now.getTime() + auth.refreshTokenTtlDays * DAY_MS);
  const rotated = await rotateSessionToken(
    db,
    session.id,
    previousHash,
    { tokenHash: hashToken(nextToken), expiresAt: refreshTokenExpiresAt },
    now,
  );
  if (!rotated) throw unauthenticated('INVALID_REFRESH_TOKEN', 'Refresh token déjà utilisé');

  const access = await issueAccessToken(auth, session.id, now);
  return {
    sessionId: session.id,
    accessToken: access.token,
    accessTokenExpiresAt: access.expiresAt,
    refreshToken: nextToken,
    refreshTokenExpiresAt,
  };
};
