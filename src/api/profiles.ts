import type { MaybeRefOrGetter } from 'vue'
import type { ModRequestDto } from './generated/bindings'
import type { ProfileEdits } from '~/types/profiles'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue } from 'vue'
import { toProfile, toProfileSaveRequest } from '~/utils/mappers/profiles'
import { gameKeys, useGameOpened } from './games'
import { commands } from './generated/bindings'

// Queries

function profileQuery(gameId: string, profileId: string) {
  return {
    queryKey: profileKeys.detail(gameId, profileId),
    queryFn: () => commands.getProfile(profileId),
  }
}

export function useProfile(gameId: MaybeRefOrGetter<string>, profileId: MaybeRefOrGetter<Nullable<string>>) {
  const opened = useGameOpened(gameId)
  return useQuery({
    queryKey: computed(() => profileKeys.detail(toValue(gameId), toValue(profileId)!)),
    queryFn: () => commands.getProfile(toValue(profileId)!),
    select: toProfile,
    enabled: () => !!toValue(profileId) && opened.value,
  })
}

/** Reads any profile of an opened game on demand, from the cache when it has it. */
export function useProfileReader() {
  const queryClient = useQueryClient()
  return async (gameId: string, profileId: string) => toProfile(await queryClient.fetchQuery(profileQuery(gameId, profileId)))
}

// Mutations

export function useCreateProfile() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { gameId: string, name: string, copyFrom?: Nullable<string>, makeDefault?: boolean, mods?: ModRequestDto[] }) =>
      commands.createProfile({
        gameId: input.gameId,
        name: input.name,
        default: !!input.makeDefault,
        copyFrom: input.copyFrom ?? null,
        mods: input.mods,
      }),
    onSuccess: (profile, { gameId }) => {
      queryClient.setQueryData(profileKeys.detail(gameId, profile.id), profile)
    },
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
      ],
    },
  })
}

export function useSaveProfile() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { gameId: string, profileId: string, edits: ProfileEdits }) =>
      commands.saveProfile(input.profileId, toProfileSaveRequest(input.edits)),
    onSuccess: (profile, { gameId }) => {
      queryClient.setQueryData(profileKeys.detail(gameId, profile.id), profile)
    },
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
      ],
    },
  })
}

export function useRenameProfile() {
  return useMutation({
    mutationFn: (input: { gameId: string, profileId: string, name: string }) =>
      commands.renameProfile(input.profileId, input.name),
    meta: {
      invalidates: ({ gameId, profileId }) => [
        gameKeys.detail(gameId),
        profileKeys.detail(gameId, profileId),
      ],
    },
  })
}

export function useDeleteProfile() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { gameId: string, profileId: string }) =>
      commands.deleteProfile(input.profileId),
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
      ],
    },
    onSuccess: (_, { gameId, profileId }) => {
      queryClient.removeQueries({
        queryKey: profileKeys.detail(gameId, profileId),
      })
    },
  })
}

// Keys

export const profileKeys = {
  list: (gameId: string) => [
    ...gameKeys.all(gameId),
    'profiles',
  ] as const,
  detail: (gameId: string, profileId: string) => [
    ...profileKeys.list(gameId),
    profileId,
  ] as const,
}
