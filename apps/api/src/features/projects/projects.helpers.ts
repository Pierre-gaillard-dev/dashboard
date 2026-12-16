import { EMBED_PROJECT_BLOC_KINDS, type ProjectBlocKind } from '@dashboard/shared';
import { listLanguages } from '../../data/database/core/core.queries.ts';
import { findMissingStackIds, findTakenSlugs } from '../../data/database/projects/projects.queries.ts';
import type { Deps } from '../../lib/deps.ts';
import { unprocessable } from '../../lib/errors.ts';

type Db = Deps['db'];

interface TranslationMeta {
  metaTitle: string | null;
  metaDescription: string | null;
}

const isComplete = (t: TranslationMeta) => t.metaTitle !== null && t.metaDescription !== null;

/**
 * Règle de publication : au moins une traduction complète (metaTitle et metaDescription).
 * Le projet n'apparaît dans le portfolio que dans les langues où sa traduction est complète.
 */
export const assertPublishable = (translations: readonly TranslationMeta[]) => {
  if (!translations.some(isComplete)) {
    throw unprocessable(
      'PUBLICATION_INCOMPLETE',
      'Pour publier, au moins une traduction doit avoir un metaTitle et une metaDescription',
    );
  }
};

/** Un projet publié doit garder au moins une traduction complète. */
export const assertStillPublishable = (isPublic: boolean, translations: readonly TranslationMeta[]) => {
  if (isPublic && !translations.some(isComplete)) {
    throw unprocessable(
      'PUBLICATION_INCOMPLETE',
      'Un projet publié doit garder au moins une traduction avec metaTitle et metaDescription',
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

/** Langues d'une liste de traductions : connues et sans doublon. */
export const assertTranslationLanguages = async (db: Db, codes: readonly string[]) => {
  if (new Set(codes).size !== codes.length) {
    throw unprocessable('DUPLICATE_LANGUAGE', 'Une langue apparaît plusieurs fois dans les traductions');
  }
  const known = new Set((await listLanguages(db)).map((l) => l.code));
  const unknown = codes.filter((code) => !known.has(code));
  if (unknown.length > 0)
    throw unprocessable('UNKNOWN_LANGUAGE', `Langues inconnues : ${unknown.join(', ')}`);
};

/** Seuls les blocs `demo` et `video` ont une intégration. */
export const assertHasIntegration = (kind: ProjectBlocKind) => {
  if (!(EMBED_PROJECT_BLOC_KINDS as readonly string[]).includes(kind)) {
    throw unprocessable('BLOC_WITHOUT_INTEGRATION', `Un bloc ${kind} n’a pas d’intégration`);
  }
};
