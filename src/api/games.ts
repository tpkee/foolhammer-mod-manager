import type { MaybeRefOrGetter } from 'vue'
import type { GameRequestDto } from './generated/bindings'
import type { Game } from '~/types/games'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue } from 'vue'
import { commands } from './generated/bindings'
import { packKeys } from './packs'
import { profileKeys } from './profiles'
import { saveKeys } from './saves'

export function useSupportedGames() {
  return useQuery({
    queryKey: gameKeys.supported(),
    queryFn: () => commands.getSupportedGames(),
  })
}

export function useInstalledGames() {
  return useQuery({
    queryKey: gameKeys.installed(),
    queryFn: () => commands.getInstalledGames(),
  })
}

export function useOpenGame(gameId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  return useQuery({
    queryKey: computed(() => gameKeys.open(toValue(gameId))),
    queryFn: async () => {
      const game = await commands.openGame(toValue(gameId))
      queryClient.setQueryData(gameKeys.detail(game.gameId), game)
      return game
    },
  })
}

export function useGameOpened(gameId: MaybeRefOrGetter<string>) {
  const { isSuccess } = useOpenGame(gameId)
  return isSuccess
}

export function useGame(gameId: MaybeRefOrGetter<string>) {
  const opened = useGameOpened(gameId)
  return useQuery({
    queryKey: computed(() => gameKeys.detail(toValue(gameId))),
    queryFn: () => commands.getGame(toValue(gameId)),
    enabled: () => opened.value,
  })
}

export function useUpdateGame() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { gameId: string, payload: GameRequestDto }) =>
      commands.updateGame(input.gameId, input.payload),
    onSuccess: (game) => {
      queryClient.setQueryData(gameKeys.detail(game.gameId), game)
    },
    // New folders: packs rescanned, saves elsewhere, profile mods resolved again
    meta: {
      invalidates: (_, game: Game) => gameFolderKeys(game.gameId),
    },
  })
}

export function useReopenGame() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (gameId: string) => commands.openGame(gameId),
    onSuccess: (game) => {
      queryClient.setQueryData(gameKeys.open(game.gameId), game)
      queryClient.setQueryData(gameKeys.detail(game.gameId), game)
    },
    meta: {
      invalidates: (_, game: Game) => gameFolderKeys(game.gameId),
    },
  })
}

export function useSetDefaultProfile() {
  return useMutation({
    mutationFn: (input: { gameId: string, profileId: string }) =>
      commands.setDefaultProfile(input.profileId),
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
      ],
    },
  })
}

function gameFolderKeys(gameId: string) {
  return [
    packKeys.list(gameId),
    saveKeys.list(gameId),
    profileKeys.list(gameId),
  ]
}

export const gameKeys = {
  supported: () => ['supportedGames'] as const,
  installed: () => ['installedGames'] as const,
  open: (gameId: string) => ['gameOpen', gameId] as const,
  all: (gameId: string) => ['game', gameId] as const,
  detail: (gameId: string) => [
    ...gameKeys.all(gameId),
    'detail',
  ] as const,
}
