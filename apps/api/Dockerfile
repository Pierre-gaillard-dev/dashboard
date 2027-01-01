# Image de production de l'API. Build depuis la racine du dépôt :
#   docker build -f apps/api/Dockerfile .
FROM node:26-slim AS base
# Node 26 ne fournit plus corepack : pnpm est installé explicitement (version de package.json).
RUN npm install -g pnpm@12.29.0
WORKDIR /repo

FROM base AS build
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml tsconfig.base.json ./
COPY apps/api/package.json apps/api/
COPY packages/shared/package.json packages/shared/
RUN pnpm install --frozen-lockfile --filter @dashboard/api...
COPY packages/shared packages/shared
COPY apps/api apps/api
RUN pnpm --filter @dashboard/api build \
 && pnpm --filter @dashboard/api deploy --prod --legacy /prod/api

FROM node:26-slim AS runtime
ENV NODE_ENV=production
# Fichiers joints aux tickets : un volume se monte ici, et garde le propriétaire du dossier.
ENV ATTACHMENTS_DIR=/data/attachments
RUN mkdir -p /data/attachments && chown node:node /data/attachments
WORKDIR /app
COPY --from=build --chown=node:node /prod/api/package.json ./
COPY --from=build --chown=node:node /prod/api/node_modules ./node_modules
COPY --from=build --chown=node:node /repo/apps/api/dist ./dist
COPY --from=build --chown=node:node /repo/apps/api/drizzle ./drizzle
USER node
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
  CMD ["node", "-e", "fetch(`http://127.0.0.1:${process.env.PORT ?? 3000}/health`).then((r) => process.exit(r.ok ? 0 : 1), () => process.exit(1))"]
# Les migrations sont appliquées au démarrage, avant l'ouverture du port.
CMD ["node", "dist/index.mjs"]
