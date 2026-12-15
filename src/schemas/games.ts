import { z } from 'zod'
import { GroupResponseSchema } from './groups'
import { ProfileSummarySchema } from './profiles'

export const GameResponseSchema = z.object({
  profiles: z.array(ProfileSummarySchema).default([]),
  groups: z.array(GroupResponseSchema).default([]),
  /** Pack name -> custom name, installed or not. */
  customNames: z.record(z.string(), z.string()).default({}),
  defaultProfile: z.string().nullish(),
  gameId: z.string(),
  gamePath: z.string().nullish(),
  savesPath: z.string().nullish(),
  modsPath: z.string().nullish(),
  workshopPath: z.string().nullish(),
})

/** Payload of the `game_changed` event. */
export const GameChangedSchema = z.object({
  gameId: z.string(),
  packs: z.boolean(),
  saves: z.boolean(),
})
