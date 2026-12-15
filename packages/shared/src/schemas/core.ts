import { z } from '@hono/zod-openapi';
import { LanguageCodeSchema } from './common.ts';

export const LanguageSchema = z
  .object({
    code: LanguageCodeSchema,
    name: z.string().openapi({ example: 'Français' }),
  })
  .openapi('Language');

export type Language = z.infer<typeof LanguageSchema>;

export const HealthSchema = z
  .object({
    status: z.literal('ok'),
  })
  .openapi('Health');
