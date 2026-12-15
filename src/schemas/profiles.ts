import { z } from 'zod'
import { ModRequestSchema, ModResponseSchema } from './mods'

export const ProfileResponseSchema = z.object({
  id: z.string(),
  name: z.string(),
  mods: z.array(ModResponseSchema),
  manualMode: z.boolean(),
  groups: z.array(z.string()),
})

/** A profile as lists show it, without its resolved mods. */
export const ProfileSummarySchema = z.object({
  id: z.string(),
  name: z.string(),
  manualMode: z.boolean(),
  groups: z.array(z.string()),
  /** Names of the mods the profile shows. */
  mods: z.array(z.string()),
  /** Installed mods turned on. */
  enabledCount: z.number(),
})

export const ProfileRequestSchema = z.object({
  gameId: z.string(),
  name: z.string(),
  default: z.boolean().nullish(),
  manualMode: z.boolean().nullish(),
  groups: z.array(z.string()).optional(),
  mods: z.array(ModRequestSchema).optional(),
  /** Start as a copy of this profile (its mods, groups and mode). */
  copyFrom: z.string().nullish(),
})
