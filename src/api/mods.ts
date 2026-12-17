import { useMutation } from '@tanstack/vue-query'
import { gameKeys } from './games'
import { commands } from './generated/bindings'
import { profileKeys } from './profiles'

// Mutations

/** Sets the name shown for a pack in every profile of the game; `null` clears it. */
export function useRenameMod() {
  return useMutation({
    mutationFn: (input: { gameId: string, name: string, customName: Nullable<string> }) =>
      commands.renameMod(input.gameId, input.name, input.customName ?? null),
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
        profileKeys.list(gameId),
      ],
    },
  })
}
