import type { UpdateUserSettingsDto } from './generated/bindings'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { commands } from './generated/bindings'

// Queries

export function useSettings() {
  return useQuery({
    queryKey: settingsKeys.all(),
    queryFn: () => commands.getUserSettings(),
  })
}

// Mutations

function useSettingsMutation<T>(run: (input: T) => Promise<unknown>) {
  return useMutation({
    mutationFn: run,
    meta: {
      invalidates: [
        settingsKeys.all(),
      ],
    },
  })
}

export function useUpdateSettings() {
  return useSettingsMutation((payload: UpdateUserSettingsDto) => commands.updateSettings(payload))
}

export function useSetDefaultGame() {
  return useSettingsMutation((gameId: string) => commands.setDefaultGame(gameId))
}

export function useSetInvertModNames() {
  return useSettingsMutation((invert: boolean) => commands.setInvertModNames(invert))
}

export function useSetSetupStep() {
  return useSettingsMutation((step: number) => commands.setSetupStep(step))
}

export function useCompleteSetup() {
  return useSettingsMutation(() => commands.completeSetup())
}

// Keys

export const settingsKeys = {
  all: () => ['settings'] as const,
}
