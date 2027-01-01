import { randomUUID } from 'node:crypto';
import {
  createAttachmentRoute,
  createLabelRoute,
  createStatusRoute,
  createTicketRoute,
  deleteAttachmentRoute,
  deleteLabelRoute,
  deleteStatusRoute,
  deleteTicketRoute,
  getAttachmentContentRoute,
  getTicketRoute,
  listAttachmentsRoute,
  listLabelsRoute,
  listStatusesRoute,
  listTicketsRoute,
  moveTicketRoute,
  restoreAttachmentRoute,
  updateLabelRoute,
  updateStatusRoute,
  updateTicketRoute,
} from '@dashboard/shared';
import { bodyLimit } from 'hono/body-limit';
import { projectExists } from '../../data/database/projects/projects.queries.ts';
import {
  createAttachment,
  createLabel,
  createStatus,
  createTicket,
  deleteLabel,
  deleteStatus,
  deleteTicket,
  moveTicket,
  removeAttachment,
  restoreAttachment,
  updateLabel,
  updateStatus,
  updateTicket,
} from '../../data/database/tickets/tickets.mutations.ts';
import {
  findAttachment,
  findFirstStatusOfCategory,
  findTicket,
  isSelfOrDescendant,
  listAttachments,
  listLabels,
  listStatuses,
  listTickets,
  ticketExists,
} from '../../data/database/tickets/tickets.queries.ts';
import {
  attachmentStorageKey,
  deleteAttachmentFile,
  readAttachmentFile,
  writeAttachmentFile,
} from '../../data/files/attachments.files.ts';
import type { Deps } from '../../lib/deps.ts';
import { AppError, notFound, unprocessable } from '../../lib/errors.ts';
import { createRouter } from '../../lib/router.ts';
import { toAttachmentDto, toTicketDto } from './tickets.dto.ts';
import {
  assertLabelsInProject,
  assertParentInProject,
  attachmentDisposition,
  attachmentFileName,
  attachmentMimeType,
  attachmentRestoreLimit,
  nextStatusDates,
  requireStatus,
} from './tickets.helpers.ts';

/** Ce qu'un envoi ajoute au fichier : les en-têtes et les frontières de sa partie `multipart`. */
const MULTIPART_OVERHEAD_BYTES = 64 * 1024;

export const ticketsRoutes = ({ db, config }: Deps) => {
  const { dir, maxBytes } = config.attachments;
  const tooLarge = () =>
    new AppError(413, 'ATTACHMENT_TOO_LARGE', `Fichier trop lourd : ${String(maxBytes)} octets au plus`);

  const router = createRouter();
  // Un envoi trop lourd est refusé pendant sa lecture, sans le garder en mémoire.
  router.use(
    createAttachmentRoute.getRoutingPath(),
    bodyLimit({
      maxSize: maxBytes + MULTIPART_OVERHEAD_BYTES,
      onError: () => {
        throw tooLarge();
      },
    }),
  );

  return (
    router
      /* ───────────── Statuts ───────────── */

      .openapi(listStatusesRoute, async (c) => c.json(await listStatuses(db), 200))

      .openapi(createStatusRoute, async (c) => c.json(await createStatus(db, c.req.valid('json')), 201))

      .openapi(updateStatusRoute, async (c) => {
        const row = await updateStatus(db, c.req.valid('param').id, c.req.valid('json'));
        if (!row) throw notFound('Statut');
        return c.json(row, 200);
      })

      .openapi(deleteStatusRoute, async (c) => {
        if (!(await deleteStatus(db, c.req.valid('param').id))) throw notFound('Statut');
        return c.body(null, 204);
      })

      /* ───────────── Labels ───────────── */

      .openapi(listLabelsRoute, async (c) => {
        const { projectId } = c.req.valid('param');
        if (!(await projectExists(db, projectId))) throw notFound('Projet');
        return c.json(await listLabels(db, projectId), 200);
      })

      .openapi(createLabelRoute, async (c) => {
        const { projectId } = c.req.valid('param');
        if (!(await projectExists(db, projectId))) throw notFound('Projet');
        return c.json(await createLabel(db, projectId, c.req.valid('json')), 201);
      })

      .openapi(updateLabelRoute, async (c) => {
        const row = await updateLabel(db, c.req.valid('param').id, c.req.valid('json'));
        if (!row) throw notFound('Label');
        return c.json(row, 200);
      })

      .openapi(deleteLabelRoute, async (c) => {
        if (!(await deleteLabel(db, c.req.valid('param').id))) throw notFound('Label');
        return c.body(null, 204);
      })

      /* ───────────── Tickets ───────────── */

      .openapi(listTicketsRoute, async (c) => {
        const { projectId } = c.req.valid('param');
        if (!(await projectExists(db, projectId))) throw notFound('Projet');
        const includeArchived = c.req.valid('query').includeArchived === 'true';
        return c.json((await listTickets(db, projectId, { includeArchived })).map(toTicketDto), 200);
      })

      .openapi(createTicketRoute, async (c) => {
        const { projectId } = c.req.valid('param');
        const { labelIds = [], statusId, parentId = null, ...values } = c.req.valid('json');
        if (!(await projectExists(db, projectId))) throw notFound('Projet');

        const status = statusId
          ? await requireStatus(db, statusId)
          : await findFirstStatusOfCategory(db, 'todo');
        if (!status) throw unprocessable('NO_DEFAULT_STATUS', 'Aucun statut de catégorie todo n’existe');
        if (parentId) await assertParentInProject(db, projectId, parentId);
        await assertLabelsInProject(db, projectId, labelIds);

        const dates = nextStatusDates(null, status.category, { startDate: null, endDate: null }, new Date());
        const ticket = await createTicket(
          db,
          { ...values, ...dates, projectId, parentId, statusId: status.id },
          labelIds,
        );
        return c.json(toTicketDto(ticket), 201);
      })

      .openapi(getTicketRoute, async (c) => {
        const ticket = await findTicket(db, c.req.valid('param').id);
        if (!ticket) throw notFound('Ticket');
        return c.json(toTicketDto(ticket), 200);
      })

      .openapi(updateTicketRoute, async (c) => {
        const { id } = c.req.valid('param');
        const { labelIds, ...values } = c.req.valid('json');
        const current = await findTicket(db, id);
        if (!current) throw notFound('Ticket');
        if (labelIds) await assertLabelsInProject(db, current.projectId, labelIds);

        const ticket = await updateTicket(db, id, values, labelIds);
        if (!ticket) throw notFound('Ticket');
        return c.json(toTicketDto(ticket), 200);
      })

      .openapi(deleteTicketRoute, async (c) => {
        if (!(await deleteTicket(db, c.req.valid('param').id))) throw notFound('Ticket');
        return c.body(null, 204);
      })

      .openapi(moveTicketRoute, async (c) => {
        const { id } = c.req.valid('param');
        const move = c.req.valid('json');
        const current = await findTicket(db, id);
        if (!current) throw notFound('Ticket');

        const parentId = move.parentId === undefined ? current.parentId : move.parentId;
        if (parentId !== null && parentId !== current.parentId) {
          await assertParentInProject(db, current.projectId, parentId);
          if (await isSelfOrDescendant(db, current.id, parentId)) {
            throw unprocessable('INVALID_PARENT', 'Un ticket ne peut pas devenir le descendant de lui-même');
          }
        }

        const fromStatus = await requireStatus(db, current.statusId);
        const toStatus = move.statusId ? await requireStatus(db, move.statusId) : fromStatus;
        const dates = nextStatusDates(fromStatus.category, toStatus.category, current, new Date());

        const ticket = await moveTicket(db, current, {
          statusId: toStatus.id,
          parentId,
          position: move.position,
          ...dates,
        });
        if (!ticket) throw notFound('Ticket');
        return c.json(toTicketDto(ticket), 200);
      })

      /* ───────────── Pièces jointes ───────────── */

      .openapi(listAttachmentsRoute, async (c) => {
        const { id } = c.req.valid('param');
        if (!(await ticketExists(db, id))) throw notFound('Ticket');
        return c.json((await listAttachments(db, id)).map(toAttachmentDto), 200);
      })

      .openapi(createAttachmentRoute, async (c) => {
        const { id: ticketId } = c.req.valid('param');
        const { file } = c.req.valid('form');
        if (!(await ticketExists(db, ticketId))) throw notFound('Ticket');
        if (file.size === 0) throw unprocessable('EMPTY_ATTACHMENT', 'Fichier vide');
        if (file.size > maxBytes) throw tooLarge();

        // Le fichier d'abord : une ligne sans fichier serait une pièce jointe illisible.
        const id = randomUUID();
        const storageKey = attachmentStorageKey(id);
        await writeAttachmentFile(dir, storageKey, new Uint8Array(await file.arrayBuffer()));
        try {
          const row = await createAttachment(db, {
            id,
            ticketId,
            fileName: attachmentFileName(file.name),
            mimeType: attachmentMimeType(file.type),
            sizeBytes: file.size,
            storageKey,
          });
          return c.json(toAttachmentDto(row), 201);
        } catch (error) {
          await deleteAttachmentFile(dir, storageKey);
          throw error;
        }
      })

      .openapi(getAttachmentContentRoute, async (c) => {
        const attachment = await findAttachment(db, c.req.valid('param').id);
        const bytes = attachment && (await readAttachmentFile(dir, attachment.storageKey));
        if (!attachment || !bytes) throw notFound('Pièce jointe');
        // Toujours un téléchargement, jamais une page : un fichier HTML ou SVG joint ne s'exécute pas ici.
        return c.body(bytes, 200, {
          'content-type': attachment.mimeType,
          'content-length': String(bytes.byteLength),
          'content-disposition': attachmentDisposition(attachment.fileName),
          'x-content-type-options': 'nosniff',
          'content-security-policy': "default-src 'none'; sandbox",
          // Le fichier d'une pièce jointe ne change jamais.
          'cache-control': 'private, max-age=31536000, immutable',
        });
      })

      .openapi(deleteAttachmentRoute, async (c) => {
        if (!(await removeAttachment(db, c.req.valid('param').id))) throw notFound('Pièce jointe');
        return c.body(null, 204);
      })

      .openapi(restoreAttachmentRoute, async (c) => {
        const row = await restoreAttachment(db, c.req.valid('param').id, attachmentRestoreLimit(new Date()));
        if (!row) throw notFound('Pièce jointe');
        return c.json(toAttachmentDto(row), 200);
      })
  );
};
