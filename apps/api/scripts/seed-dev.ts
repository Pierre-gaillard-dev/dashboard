/**
 * Remplit la base de développement avec des données de démonstration : le projet
 * « Dashboard Overkill » et deux petits projets, leurs labels et leurs tickets.
 * Passe par les fonctions d'accès aux données de l'API, donc par ses règles.
 *
 * Usage : pnpm --filter @dashboard/api db:seed            (refuse si les projets existent)
 *         pnpm --filter @dashboard/api db:seed --reset    (les supprime puis les recrée)
 *
 * Réservé à une base locale : le script refuse tout autre hôte.
 */
import type { ProjectColor } from '@dashboard/shared';
import { eq, inArray } from 'drizzle-orm';
import { createDatabase, type Database } from '../src/data/database/client.ts';
import { listLanguages } from '../src/data/database/core/core.queries.ts';
import { createBloc, createProject, createStack } from '../src/data/database/projects/projects.mutations.ts';
import { listProjects, listStacks } from '../src/data/database/projects/projects.queries.ts';
import { project } from '../src/data/database/projects/projects.tables.ts';
import type { ProjectBlocValues } from '../src/data/database/projects/projects.types.ts';
import { createLabel, createTicket, updateTicket } from '../src/data/database/tickets/tickets.mutations.ts';
import { listStatuses } from '../src/data/database/tickets/tickets.queries.ts';
import { label, ticket } from '../src/data/database/tickets/tickets.tables.ts';
import type { TicketValues } from '../src/data/database/tickets/tickets.types.ts';
import { slugify } from '../src/lib/slug.ts';

const LOCAL_HOSTS = new Set(['localhost', '127.0.0.1', '[::1]']);

type Category = 'todo' | 'in_progress' | 'done';

interface SeedTicket {
  name: string;
  status: Category;
  label?: string;
  priority?: TicketValues['priority'];
  body?: string;
  /** Jour de début et de fin, `AAAA-MM-JJ`. */
  start?: string;
  end?: string;
  archived?: boolean;
  /** Sous-tickets : nom, et `true` s'il est terminé. */
  subs?: [name: string, done?: boolean][];
}

interface SeedProject {
  name: string;
  color: ProjectColor;
  githubUrl?: string;
  startDate?: string;
  /** Une traduction française complète rend le projet publiable. */
  meta?: { title: string; description: string };
  stacks?: string[];
  blocs?: ProjectBlocValues[];
  labels: [name: string, color: string][];
  tickets: SeedTicket[];
}

const STACKS: [title: string, color: string][] = [
  ['TypeScript', '#3178C6'],
  ['Hono', '#E36002'],
  ['PostgreSQL', '#336791'],
  ['Rust', '#B7410E'],
  ['GTK 4', '#4A86CF'],
];

const text = (title: string, content: string): ProjectBlocValues => ({
  kind: 'text',
  integrationUrl: null,
  translations: [{ languageCode: 'fr', title, content }],
});

const PROJECTS: SeedProject[] = [
  {
    name: 'Dashboard Overkill',
    color: 'blue',
    githubUrl: 'https://github.com/Pierre-gaillard-dev/dashboard',
    startDate: '2026-11-02',
    meta: {
      title: 'Dashboard Overkill',
      description:
        'Un tableau de bord personnel qui réunit projets, tickets et diagrammes, avec des apps natives pour Ubuntu et Android.',
    },
    stacks: ['TypeScript', 'Hono', 'PostgreSQL', 'Rust', 'GTK 4'],
    blocs: [
      text(
        'Pourquoi ce projet',
        'Un seul endroit pour suivre les projets personnels : leurs tickets, leurs diagrammes et leur page de portfolio.',
      ),
      {
        kind: 'video',
        integrationUrl: 'https://example.com/visite-app-desktop',
        translations: [
          { languageCode: 'fr', title: "Visite de l'app desktop", content: "Un tour de l'app Ubuntu." },
        ],
      },
      text(
        'Architecture du monorepo',
        'Une API et des apps web gérées par pnpm, et des apps natives qui ne passent que par le contrat OpenAPI.',
      ),
    ],
    labels: [
      ['Kanban', '#5A78C8'],
      ['Interface', '#D7775A'],
      ['Diagrammes', '#3FA886'],
      ['Serveur', '#F4B05F'],
    ],
    tickets: [
      { name: 'Pièces jointes des tickets', status: 'todo', label: 'Kanban', priority: 'medium' },
      { name: "Page d'accueil avec les planètes", status: 'todo', label: 'Interface' },
      { name: 'CORS pour les apps web', status: 'todo', label: 'Serveur', priority: 'high' },
      { name: 'Raccourcis clavier des tickets', status: 'todo', label: 'Kanban', priority: 'low' },
      { name: 'Taille maximale des fichiers', status: 'todo', label: 'Kanban' },
      {
        name: 'Version 1.0',
        status: 'todo',
        subs: [['Synchronisation hors ligne'], ['Installation sur Ubuntu'], ['Sauvegardes du serveur', true]],
      },
      {
        name: 'Brancher la palette Ctrl K',
        status: 'in_progress',
        label: 'Interface',
        priority: 'urgent',
        start: '2026-12-17',
        body: 'La palette ouvre un projet, un ticket ou lance une commande. Elle lit les actions déjà déclarées par la fenêtre, sans liste tenue à la main.',
        subs: [
          ['Lister les actions de la fenêtre', true],
          ['Chercher dans les tickets', true],
          ['Navigation au clavier'],
        ],
      },
      {
        name: 'Routes des diagrammes',
        status: 'in_progress',
        label: 'Diagrammes',
        start: '2026-12-19',
        subs: [
          ['Lire un diagramme'],
          ['Enregistrer un diagramme'],
          ['Importer depuis GitHub'],
          ['Tester les routes'],
        ],
      },
      {
        name: 'Barre latérale repliable',
        status: 'done',
        label: 'Interface',
        start: '2026-12-20',
        end: '2026-12-22',
      },
      {
        name: 'Fondu entre les thèmes',
        status: 'done',
        label: 'Interface',
        start: '2026-12-21',
        end: '2026-12-22',
      },
      {
        name: 'Design system desktop',
        status: 'done',
        label: 'Interface',
        start: '2026-12-16',
        end: '2026-12-21',
      },
      { name: 'Règle de publication du portfolio', status: 'done', start: '2026-12-17', end: '2026-12-18' },
      {
        name: 'Contrat OpenAPI généré',
        status: 'done',
        label: 'Serveur',
        start: '2026-11-25',
        end: '2026-11-28',
      },
      {
        name: 'Dates automatiques des tickets',
        status: 'done',
        label: 'Kanban',
        start: '2026-11-23',
        end: '2026-11-24',
      },
      { name: 'Schéma de la base', status: 'done', label: 'Serveur', start: '2026-11-05', end: '2026-11-12' },
      {
        name: "Essai d'une interface web pour Ubuntu",
        status: 'done',
        label: 'Interface',
        start: '2026-12-18',
        end: '2026-12-20',
        archived: true,
      },
      { name: 'Statuts propres à chaque projet', status: 'todo', label: 'Kanban', archived: true },
    ],
  },
  {
    name: 'Portfolio',
    color: 'copper',
    labels: [
      ['Contenu', '#5A78C8'],
      ['Interface', '#D7775A'],
    ],
    tickets: [
      { name: 'Page en anglais', status: 'todo', label: 'Contenu' },
      { name: 'Image des projets', status: 'in_progress', label: 'Interface', start: '2026-12-20' },
    ],
  },
  {
    name: 'Éditeur de diagrammes',
    color: 'teal',
    labels: [],
    tickets: [
      { name: 'Choisir le moteur de rendu', status: 'todo' },
      { name: 'Ouvrir un fichier DBML', status: 'todo' },
    ],
  },
];

/** Midi, heure locale : le jour affiché reste le même quel que soit le fuseau. */
const day = (value: string | undefined) => (value ? new Date(`${value}T12:00:00`) : null);

const frSlug = (p: SeedProject) => slugify(p.name);

const removeSeededProjects = async (db: Database) => {
  const slugs = new Set(PROJECTS.map(frSlug));
  const ids = (await listProjects(db))
    .filter((p) => p.translations.some((t) => t.languageCode === 'fr' && slugs.has(t.slug)))
    .map((p) => p.id);
  if (ids.length === 0) return;
  await db.transaction(async (tx) => {
    // Les sous-tickets et les liaisons partent en cascade.
    await tx.delete(ticket).where(inArray(ticket.projectId, ids));
    await tx.delete(label).where(inArray(label.projectId, ids));
    for (const id of ids) await tx.delete(project).where(eq(project.id, id));
  });
};

const seedProject = async (
  db: Database,
  seed: SeedProject,
  context: { languages: string[]; statusIds: Record<Category, string>; stackIds: Map<string, string> },
) => {
  const created = await createProject(db, {
    values: { color: seed.color, githubUrl: seed.githubUrl ?? null, startDate: seed.startDate ?? null },
    translations: context.languages.map((languageCode) => ({
      languageCode,
      title: seed.name,
      slug: frSlug(seed),
      metaTitle: languageCode === 'fr' ? (seed.meta?.title ?? null) : null,
      metaDescription: languageCode === 'fr' ? (seed.meta?.description ?? null) : null,
    })),
    stackIds: (seed.stacks ?? []).flatMap((title) => context.stackIds.get(title) ?? []),
  });
  for (const bloc of seed.blocs ?? []) await createBloc(db, created.id, bloc);

  const labelIds = new Map<string, string>();
  for (const [name, color] of seed.labels) {
    const row = await createLabel(db, created.id, { name, slug: slugify(name), color });
    labelIds.set(name, row.id);
  }

  for (const t of seed.tickets) {
    const parent = await createTicket(
      db,
      {
        projectId: created.id,
        statusId: context.statusIds[t.status],
        name: t.name,
        body: t.body ?? null,
        priority: t.priority ?? null,
        startDate: day(t.start),
        endDate: day(t.end),
      },
      t.label ? [labelIds.get(t.label) ?? ''].filter(Boolean) : [],
    );
    for (const [name, done] of t.subs ?? []) {
      await createTicket(
        db,
        {
          projectId: created.id,
          parentId: parent.id,
          statusId: context.statusIds[done ? 'done' : 'todo'],
          name,
          endDate: done ? (day(t.start) ?? new Date()) : null,
        },
        [],
      );
    }
    if (t.archived) await updateTicket(db, parent.id, { isArchived: true });
  }
  return seed.tickets.length;
};

const main = async () => {
  const url = process.env.DATABASE_URL;
  if (!url) throw new Error('DATABASE_URL manquant');
  if (!LOCAL_HOSTS.has(new URL(url).hostname)) {
    throw new Error('Ce script ne remplit qu’une base locale (localhost).');
  }

  const { db, close } = createDatabase(url);
  try {
    if (process.argv.includes('--reset')) await removeSeededProjects(db);

    const slugs = new Set(PROJECTS.map(frSlug));
    const existing = (await listProjects(db)).flatMap((p) => p.translations).filter((t) => slugs.has(t.slug));
    if (existing.length > 0) {
      throw new Error('Les projets de démonstration existent déjà : relancer avec --reset pour les recréer.');
    }

    const languages = (await listLanguages(db)).map((l) => l.code);
    const statusIds = {} as Record<Category, string>;
    for (const row of (await listStatuses(db)).toReversed()) statusIds[row.category] = row.id;
    for (const category of ['todo', 'in_progress', 'done'] as const) {
      if (!statusIds[category]) throw new Error(`Aucun statut de catégorie ${category}`);
    }

    const stackIds = new Map((await listStacks(db)).map((s) => [s.title, s.id]));
    for (const [title, color] of STACKS) {
      if (stackIds.has(title)) continue;
      stackIds.set(title, (await createStack(db, { title, slug: slugify(title), color })).id);
    }

    for (const seed of PROJECTS) {
      const count = await seedProject(db, seed, { languages, statusIds, stackIds });
      console.log(`${seed.name} : ${String(count)} tickets`);
    }
  } finally {
    await close();
  }
};

await main();
