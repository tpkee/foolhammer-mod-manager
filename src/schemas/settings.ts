import { z } from 'zod'

export const SettingsResponseSchema = z.object({
  defaultGame: z.string().optional(),
  steamPath: z.string().nullable().optional(),
  steamLibraryPath: z.string().nullable().optional(),
  detectedSteamPath: z.string().nullable().optional(),
  detectedSteamLibraryPath: z.string().nullable().optional(),
  invertModNames: z.boolean().optional(),
  setupCompleted: z.boolean().optional(),
  setupStep: z.number().optional(),
})
