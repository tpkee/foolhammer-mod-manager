import type { MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { computed, toValue } from 'vue'
import { toPacks } from '~/utils/mappers/packs'
import { gameKeys, useGameOpened } from './games'
import { commands } from './generated/bindings'

// Queries

/** Packs installed for the game. */
export function usePacks(gameId: MaybeRefOrGetter<string>) {
  const opened = useGameOpened(gameId)
  return useQuery({
    queryKey: computed(() => packKeys.list(toValue(gameId))),
    queryFn: () => commands.getPacks(toValue(gameId)),
    select: toPacks,
    enabled: () => opened.value,
  })
}

// Keys

export const packKeys = {
  list: (gameId: string) => [
    ...gameKeys.all(gameId),
    'packs',
  ] as const,
}
