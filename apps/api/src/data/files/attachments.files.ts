import { mkdir, readdir, readFile, rename, rm, stat, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

/**
 * Fichiers des pièces jointes, dans le dossier `ATTACHMENTS_DIR`.
 * Un fichier est rangé sous sa clé de stockage (`storage_key` en base) : `<2 caractères>/<id>`.
 */

/** Clé de stockage du fichier d'une pièce jointe : deux niveaux, pour ne pas remplir un seul dossier. */
export const attachmentStorageKey = (id: string) => `${id.slice(0, 2)}/${id}`;

const KEY_PATTERN = /^[0-9a-f]{2}\/[0-9a-f-]{36}$/;

/** Une clé ne sort jamais du dossier : elle n'a que la forme écrite par `attachmentStorageKey`. */
const pathOf = (dir: string, key: string) => {
  if (!KEY_PATTERN.test(key)) throw new Error(`clé de stockage invalide : ${key}`);
  return join(dir, key);
};

const isMissing = (error: unknown) => error instanceof Error && 'code' in error && error.code === 'ENOENT';

/** Écrit sous un nom provisoire, puis renomme : une écriture interrompue ne laisse rien sous la clé. */
export const writeAttachmentFile = async (dir: string, key: string, bytes: Uint8Array): Promise<void> => {
  const path = pathOf(dir, key);
  await mkdir(dirname(path), { recursive: true });
  const partial = `${path}.part`;
  await writeFile(partial, bytes);
  await rename(partial, path);
};

/** Le contenu du fichier, ou null s'il n'est plus sur le disque. */
export const readAttachmentFile = async (
  dir: string,
  key: string,
): Promise<Uint8Array<ArrayBuffer> | null> => {
  try {
    const buffer = await readFile(pathOf(dir, key));
    return new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength);
  } catch (error) {
    if (isMissing(error)) return null;
    throw error;
  }
};

export const deleteAttachmentFile = (dir: string, key: string): Promise<void> =>
  rm(pathOf(dir, key), { force: true });

/**
 * Efface les fichiers qu'aucune pièce jointe ne désigne plus : ceux d'un ticket ou d'un projet effacé,
 * et les restes d'un envoi interrompu. Un fichier plus récent que `before` est laissé : son envoi
 * est peut-être en cours. Renvoie le nombre de fichiers effacés.
 */
export const sweepAttachmentFiles = async (
  dir: string,
  known: ReadonlySet<string>,
  before: Date,
): Promise<number> => {
  let folders: string[];
  try {
    folders = await readdir(dir);
  } catch (error) {
    if (isMissing(error)) return 0;
    throw error;
  }
  let swept = 0;
  for (const folder of folders) {
    const folderPath = join(dir, folder);
    if (!(await stat(folderPath)).isDirectory()) continue;
    for (const name of await readdir(folderPath)) {
      if (known.has(`${folder}/${name}`)) continue;
      const path = join(folderPath, name);
      const info = await stat(path);
      if (!info.isFile() || info.mtime >= before) continue;
      await rm(path, { force: true });
      swept += 1;
    }
  }
  return swept;
};
