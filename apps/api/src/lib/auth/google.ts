import { decodeIdToken, Google, generateCodeVerifier, generateState, OAuth2RequestError } from 'arctic';
import { createRemoteJWKSet, errors as joseErrors, jwtVerify } from 'jose';
import { z } from 'zod';
import type { AuthConfig } from '../../config.ts';
import { AppError } from '../errors.ts';

export interface GoogleIdentity {
  email: string;
  emailVerified: boolean;
}

/** Accès à Google, injecté dans l'app (remplacé par un faux dans les tests). */
export interface GoogleAuth {
  /** URL d'autorisation (web, PKCE) + state et code verifier à garder côté client (cookies). */
  startWebLogin(): { url: URL; state: string; codeVerifier: string };
  /** Échange le code reçu sur le callback web contre l'identité Google. */
  exchangeCode(code: string, codeVerifier: string): Promise<GoogleIdentity>;
  /** Vérifie un ID token envoyé par une app native (signature, émetteur, audience, expiration). */
  verifyIdToken(idToken: string): Promise<GoogleIdentity>;
}

const SCOPES = ['openid', 'email'];
const GOOGLE_ISSUERS = ['https://accounts.google.com', 'accounts.google.com'];
const GOOGLE_JWKS_URL = new URL('https://www.googleapis.com/oauth2/v3/certs');

const IdTokenClaimsSchema = z.object({
  email: z.email(),
  email_verified: z.boolean().optional(),
});

const toIdentity = (claims: unknown): GoogleIdentity => {
  const parsed = IdTokenClaimsSchema.safeParse(claims);
  if (!parsed.success)
    throw new AppError(401, 'INVALID_GOOGLE_TOKEN', 'ID token Google sans email exploitable');
  return { email: parsed.data.email.toLowerCase(), emailVerified: parsed.data.email_verified === true };
};

const notConfigured = (what: string) =>
  new AppError(503, 'GOOGLE_NOT_CONFIGURED', `Connexion Google non configurée (${what})`);

export const createGoogleAuth = (auth: Pick<AuthConfig, 'googleWeb' | 'googleAudiences'>): GoogleAuth => {
  const web = auth.googleWeb
    ? new Google(auth.googleWeb.clientId, auth.googleWeb.clientSecret, auth.googleWeb.redirectUri)
    : null;
  const jwks = createRemoteJWKSet(GOOGLE_JWKS_URL);

  return {
    startWebLogin() {
      if (!web) throw notConfigured('client web');
      const state = generateState();
      const codeVerifier = generateCodeVerifier();
      return { url: web.createAuthorizationURL(state, codeVerifier, SCOPES), state, codeVerifier };
    },

    async exchangeCode(code, codeVerifier) {
      if (!web) throw notConfigured('client web');
      try {
        const tokens = await web.validateAuthorizationCode(code, codeVerifier);
        // ID token reçu directement de Google en TLS : pas besoin de revérifier sa signature (OIDC §3.1.3.7).
        return toIdentity(decodeIdToken(tokens.idToken()));
      } catch (error) {
        if (error instanceof OAuth2RequestError) {
          throw new AppError(400, 'GOOGLE_EXCHANGE_FAILED', 'Code Google invalide ou expiré');
        }
        throw error;
      }
    },

    async verifyIdToken(idToken) {
      if (auth.googleAudiences.length === 0) throw notConfigured('aucun client ID');
      try {
        const { payload } = await jwtVerify(idToken, jwks, {
          issuer: GOOGLE_ISSUERS,
          audience: auth.googleAudiences,
        });
        return toIdentity(payload);
      } catch (error) {
        if (error instanceof joseErrors.JOSEError) {
          throw new AppError(401, 'INVALID_GOOGLE_TOKEN', 'ID token Google invalide ou expiré');
        }
        throw error;
      }
    },
  };
};
