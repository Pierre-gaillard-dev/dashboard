import { findMissingStackIds, findTakenSlugs } from '../../data/database/projects/projects.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { unprocessable } from '../../lib/errors.ts';

type Db = Deps['db'];

/** Règle de publication : chaque traduction doit avoir metaTitle et metaDescription. */
export const assertPublishable = (
  translations: readonly { metaTitle: string | null; metaDescription: string | null }[],
) => {
  if (translations.length === 0 || translations.some((t) => !t.metaTitle || !t.metaDescription)) {
    throw unprocessable(
      'PUBLICATION_INCOMPLETE',
      'Pour publier, chaque traduction doit avoir un metaTitle et une metaDescription',
    );
  }
};

export const assertStacksExist = async (db: Db, stackIds: readonly string[]) => {
  const missing = await findMissingStackIds(db, stackIds);
  if (missing.length > 0) throw unprocessable('UNKNOWN_STACK', `Stacks inconnues : ${missing.join(', ')}`);
};

/** Premier slug libre dans la langue : base, base-2, base-3… */
export const freeSlug = async (db: Db, languageCode: string, base: string): Promise<string> => {
  const candidates = [base, ...Array.from({ length: 49 }, (_, i) => `${base}-${i + 2}`)];
  const taken = await findTakenSlugs(db, languageCode, candidates);
  const free = candidates.find((slug) => !taken.has(slug));
  if (!free) throw unprocessable('SLUG_UNAVAILABLE', `Aucun slug libre pour « ${base} »`);
  return free;
};
