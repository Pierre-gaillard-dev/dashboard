/** Première ligne d'un INSERT/UPDATE ... RETURNING qui doit en renvoyer exactement une. */
export const one = <T>(rows: readonly T[]): T => {
  const row = rows[0];
  if (row === undefined) throw new Error('La requête n’a renvoyé aucune ligne');
  return row;
};

/** Mise à jour partielle : une clé absente ou `undefined` laisse la colonne inchangée. */
export type Patch<T> = { [K in keyof T]?: T[K] | undefined };

/** Retire les clés `undefined` (Drizzle les ignore déjà, mais on doit savoir si la mise à jour est vide). */
export const definedOnly = <T extends object>(patch: Patch<T>): Partial<T> =>
  Object.fromEntries(Object.entries(patch).filter(([, value]) => value !== undefined)) as Partial<T>;
