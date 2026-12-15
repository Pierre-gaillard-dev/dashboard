const COMBINING_DIACRITICS = /\p{Diacritic}/gu;

/** « Mon Projet Été ! » → « mon-projet-ete ». */
export const slugify = (value: string): string =>
  value
    .normalize('NFD')
    .replace(COMBINING_DIACRITICS, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 120)
    .replace(/-+$/g, '') || 'sans-titre';
