import { useMutation, useQuery } from '@tanstack/vue-query'
import { commands } from './generated/bindings'

// Queries

/** Seeded here; `plugins/query.ts` keeps it current from backend events. */
export function useGameStatus() {
  return useQuery({
    queryKey: runnerKeys.status(),
    queryFn: () => commands.getGameStatus(),
  })
}

// Mutations (the status follows through the `game_status` event)

export function useStartGame() {
  return useMutation({
    mutationFn: (input: { gameId: string, profileId: string, saveName?: Nullable<string> }) =>
      commands.startGame(input.gameId, input.profileId, input.saveName ?? null),
  })
}

export function useStopGame() {
  return useMutation({
    mutationFn: () => commands.stopGame(),
  })
}

// Keys

export const runnerKeys = {
  status: () => ['gameStatus'] as const,
}
