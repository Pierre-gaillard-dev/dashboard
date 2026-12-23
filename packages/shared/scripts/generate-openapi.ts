/**
 * Génère packages/shared/openapi.yaml depuis les routes et schémas Zod.
 * Usage : tsx scripts/generate-openapi.ts [--check]
 *   --check : n'écrit rien, échoue si le fichier n'est pas à jour.
 */
import { readFile, writeFile } from 'node:fs/promises';
import { OpenAPIHono } from '@hono/zod-openapi';
import { stringify } from 'yaml';
import { allRoutes, openApiDocument, registerSecuritySchemes } from '../src/index.ts';

const outputPath = new URL('../openapi.yaml', import.meta.url);

const app = new OpenAPIHono();
registerSecuritySchemes(app.openAPIRegistry);
for (const route of allRoutes) {
  app.openAPIRegistry.registerPath(route);
}

const document = app.getOpenAPI31Document(openApiDocument);

// Les clients générés (apps natives) nomment leurs méthodes d'après l'operationId.
const operationIds = new Map<string, string>();
for (const [path, item] of Object.entries(document.paths ?? {})) {
  for (const method of ['get', 'put', 'post', 'delete', 'patch'] as const) {
    const operation = item[method];
    if (!operation) continue;
    const where = `${method.toUpperCase()} ${path}`;
    if (!operation.operationId) {
      console.error(`operationId manquant : ${where}`);
      process.exit(1);
    }
    const other = operationIds.get(operation.operationId);
    if (other) {
      console.error(`operationId « ${operation.operationId} » en double : ${other} et ${where}`);
      process.exit(1);
    }
    operationIds.set(operation.operationId, where);
  }
}
const header = '# FICHIER GÉNÉRÉ : ne pas modifier à la main. Source : packages/shared/src (pnpm generate)\n';
const content = header + stringify(document, { lineWidth: 0 });

if (process.argv.includes('--check')) {
  const current = await readFile(outputPath, 'utf8').catch(() => '');
  if (current !== content) {
    console.error('openapi.yaml n’est pas à jour. Lancer : pnpm --filter @dashboard/shared generate');
    process.exit(1);
  }
  console.log('openapi.yaml est à jour.');
} else {
  await writeFile(outputPath, content);
  console.log('openapi.yaml généré.');
}
