import type { MaybeRefOrGetter } from 'vue'
import type { ExportOptions, ExportTarget, GroupConflict, ImportSource } from '~/types/share'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue } from 'vue'
import { gameKeys } from './games'
import { commands } from './generated/bindings'
import { packKeys } from './packs'
import { profileKeys } from './profiles'

// Previews are read again each time they're needed: the profile, group or file may have changed.

// Queries

export function useExportPreview(target: MaybeRefOrGetter<Nullable<ExportTarget>>, options: MaybeRefOrGetter<ExportOptions>) {
  return useQuery({
    queryKey: computed(() => shareKeys.export(toValue(target)!, toValue(options))),
    queryFn: () => commands.previewExport(toValue(target)!, toValue(options)),
    enabled: () => !!toValue(target),
    staleTime: 0,
  })
}

export function useImportPreview(gameId: MaybeRefOrGetter<string>, source: MaybeRefOrGetter<Nullable<ImportSource>>) {
  return useQuery({
    queryKey: computed(() => shareKeys.import(toValue(gameId), toValue(source)!)),
    queryFn: () => commands.readImport(toValue(gameId), toValue(source)!),
    enabled: () => !!toValue(source),
    staleTime: 0,
  })
}

// Mutations

export function useSaveExport() {
  return useMutation({
    mutationFn: (input: { target: ExportTarget, options: ExportOptions, path: string }) =>
      commands.saveExport(input.target, input.options, input.path),
  })
}

/** Groups in the file are merged into ones with the same name; bundled packs get installed. */
export function useImportProfile() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { gameId: string, source: ImportSource, name: string, keepMissing: boolean }) =>
      commands.importProfile(input.gameId, {
        source: input.source,
        name: input.name,
        keepMissing: input.keepMissing,
      }),
    onSuccess: (profile, { gameId }) => {
      queryClient.setQueryData(profileKeys.detail(gameId, profile.id), profile)
    },
    meta: { invalidates: importedKeys },
  })
}

/** Resolves to the group's id: the existing one when merged. */
export function useImportGroup() {
  return useMutation({
    mutationFn: (input: { gameId: string, source: ImportSource, name: string, onConflict: GroupConflict, keepMissing: boolean, profiles: string[] }) =>
      commands.importGroup(input.gameId, {
        source: input.source,
        name: input.name,
        onConflict: input.onConflict,
        keepMissing: input.keepMissing,
        profiles: input.profiles,
      }),
    meta: { invalidates: importedKeys },
  })
}

function importedKeys({ gameId }: { gameId: string }) {
  return [
    gameKeys.detail(gameId),
    profileKeys.list(gameId),
    packKeys.list(gameId),
  ]
}

// Keys

export const shareKeys = {
  all: () => ['share'] as const,
  export: (target: ExportTarget, options: ExportOptions) => [
    ...shareKeys.all(),
    'export',
    target,
    options,
  ] as const,
  import: (gameId: string, source: ImportSource) => [
    ...shareKeys.all(),
    'import',
    gameId,
    source,
  ] as const,
}
