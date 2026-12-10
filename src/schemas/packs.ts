import { z } from 'zod'

export const PackResponseSchema = z.object({
  name: z.string(),
  /** Display name set for the game, shared by profiles and groups. */
  customName: z.string().nullish(),
  path: z.string(),
  image: z.string().nullable(),
  lastUpdated: z.string().nullable(),
  fromSteamWorkshop: z.boolean(),
})
