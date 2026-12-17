import { useMutation } from '@tanstack/vue-query'
import { gameKeys } from './games'
import { commands } from './generated/bindings'
import { profileKeys } from './profiles'

// Groups come with the game (`useGame`); a profile's mods depend on its linked groups.

function groupDataKeys({ gameId }: { gameId: string }) {
  return [
    gameKeys.detail(gameId),
    profileKeys.list(gameId),
  ]
}

// Mutations

/** Resolves to the new group's id. */
export function useCreateGroup() {
  return useMutation({
    mutationFn: (input: { gameId: string, name: string, mods: string[], profiles?: string[] }) =>
      commands.createGroup({
        gameId: input.gameId,
        name: input.name,
        mods: input.mods,
        profiles: input.profiles ?? [],
      }),
    meta: { invalidates: groupDataKeys },
  })
}

export function useRenameGroup() {
  return useMutation({
    mutationFn: (input: { gameId: string, groupId: string, name: string }) =>
      commands.renameGroup(input.groupId, input.name),
    meta: {
      invalidates: ({ gameId }) => [
        gameKeys.detail(gameId),
      ],
    },
  })
}

export function useDeleteGroup() {
  return useMutation({
    mutationFn: (input: { gameId: string, groupId: string }) =>
      commands.deleteGroup(input.groupId),
    meta: { invalidates: groupDataKeys },
  })
}

export function useSetGroupMods() {
  return useMutation({
    mutationFn: (input: { gameId: string, groupId: string, mods: string[] }) =>
      commands.setGroupMods(input.groupId, input.mods),
    meta: { invalidates: groupDataKeys },
  })
}

export function useAddGroupProfile() {
  return useMutation({
    mutationFn: (input: { gameId: string, groupId: string, profileId: string }) =>
      commands.addGroupProfile(input.groupId, input.profileId),
    meta: { invalidates: groupDataKeys },
  })
}

export function useRemoveGroupProfile() {
  return useMutation({
    mutationFn: (input: { gameId: string, groupId: string, profileId: string, keepMods: boolean }) =>
      commands.removeGroupProfile(input.groupId, input.profileId, input.keepMods),
    meta: { invalidates: groupDataKeys },
  })
}
