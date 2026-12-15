import type { z } from 'zod'
import type { GameChangedSchema, GameResponseSchema } from '~/schemas'

export type GameResponseDto = z.infer<typeof GameResponseSchema>
export type GameChangedDto = z.infer<typeof GameChangedSchema>
