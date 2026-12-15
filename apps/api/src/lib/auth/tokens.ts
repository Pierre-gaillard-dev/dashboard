import { createHash, randomBytes } from 'node:crypto';
import { errors, jwtVerify, SignJWT } from 'jose';

const ISSUER = 'dashboard-api';
const AUDIENCE = 'dashboard';

export interface AccessTokenClaims {
  sessionId: string;
  email: string;
}

const key = (secret: string) => new TextEncoder().encode(secret);

/** Access token : JWT HS256 court, qui porte l'id de session (`sid`) et l'email (`sub`). */
export const signAccessToken = async (
  secret: string,
  claims: AccessTokenClaims,
  ttlSeconds: number,
  now = new Date(),
): Promise<{ token: string; expiresAt: Date }> => {
  const issuedAt = Math.floor(now.getTime() / 1000);
  const expiresAt = new Date((issuedAt + ttlSeconds) * 1000);
  const token = await new SignJWT({ sid: claims.sessionId })
    .setProtectedHeader({ alg: 'HS256' })
    .setSubject(claims.email)
    .setIssuer(ISSUER)
    .setAudience(AUDIENCE)
    .setIssuedAt(issuedAt)
    .setExpirationTime(Math.floor(expiresAt.getTime() / 1000))
    .sign(key(secret));
  return { token, expiresAt };
};

/** Renvoie null si le token est invalide, expiré ou mal formé. */
export const verifyAccessToken = async (secret: string, token: string): Promise<AccessTokenClaims | null> => {
  try {
    const { payload } = await jwtVerify(token, key(secret), {
      issuer: ISSUER,
      audience: AUDIENCE,
      algorithms: ['HS256'],
    });
    if (typeof payload.sid !== 'string' || typeof payload.sub !== 'string') return null;
    return { sessionId: payload.sid, email: payload.sub };
  } catch (error) {
    if (error instanceof errors.JOSEError) return null;
    throw error;
  }
};

/** Refresh token opaque (256 bits). Seul son hash est stocké en base. */
export const generateRefreshToken = (): string => randomBytes(32).toString('base64url');

export const hashToken = (token: string): string => createHash('sha256').update(token).digest('hex');
