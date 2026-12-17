import type { MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { computed, toValue } from 'vue'
import { gameKeys, useGameOpened } from './games'
import { commands } from './generated/bindings'

// Queries

export function useSaves(gameId: MaybeRefOrGetter<string>) {
  const opened = useGameOpened(gameId)
  return useQuery({
    queryKey: computed(() => saveKeys.list(toValue(gameId))),
    queryFn: () => commands.getSaves(toValue(gameId)),
    enabled: () => opened.value,
  })
}

// Keys

export const saveKeys = {
  list: (gameId: string) => [
    ...gameKeys.all(gameId),
    'saves',
  ] as const,
}
