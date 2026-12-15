<template>
  <TooltipProvider>
    <NuxtLoadingIndicator color="#7C3AED" />
    <NuxtRouteAnnouncer />
    <div v-if="showSetup" class="flex min-h-screen bg-bg text-fg">
      <setup-wizard />
    </div>
    <div v-else class="flex min-h-screen bg-bg text-fg">
      <app-nav :games="listSupportedGames" />

      <main class="flex-1 min-w-0 flex flex-col">
        <app-top-bar />
        <NuxtPage />
      </main>
    </div>

    <app-toast />
    <app-tour />
  </TooltipProvider>
</template>

<script setup lang="ts">
import type { SettingsResponseDto } from '~/types/dto'
import { GameChangedSchema } from '~/schemas'

// Stores
const settingsStore = useSettingsStore()
const gameStore = useGameStore()
const draft = useDraftStore()
const runner = useRunnerStore()

// Reactive state
const { locale } = useI18n()

// Fetching
const { data: listSupportedGames } = await useAsyncData<string[]>(`supported-games`, () => useTauriInvoke('get_supported_games'), {
  default: () => [],
})

const { data: userSettings, refresh: refreshUserSettings } = await useAsyncData<Nullable<SettingsResponseDto>>('user-settings', () => useTauriInvoke('get_user_settings'), {
  default: () => null,
})

// Computed
// Only on first run, until setup is completed
const showSetup = computed(() => userSettings.value?.setupCompleted === false)

// Non reactive state
const unlistenUserSettings = useTauriListener('update_user_settings', _e => refreshUserSettings())
const unlistenGameChanged = useTauriListener('game_changed', (event) => {
  if (GameChangedSchema.parse(event.payload).gameId === gameStore.selectedGame)
    gameStore.fetchGame().catch(() => {})
})
const unlistenGameStatus = runner.init()

// Watchers
watch(userSettings, (newSettings) => {
  settingsStore.setSettings(newSettings)

  if (!gameStore.selectedGame && newSettings?.defaultGame) {
    gameStore.setGameId(newSettings.defaultGame)
  }
}, { immediate: true })

// Draft shortcuts: Ctrl/Cmd + Z, Ctrl/Cmd + Shift + Z, Ctrl/Cmd + S
onKeyStroke((event) => {
  if (!(event.ctrlKey || event.metaKey) || event.altKey)
    return
  const key = event.key.toLowerCase()
  const inField = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement

  if (key === 's') {
    event.preventDefault()
    draft.save().catch(() => {})
  }
  else if (key === 'z' && !inField) {
    event.preventDefault()
    event.shiftKey
      ? draft.redo()
      : draft.undo()
  }
})

// Misc
useHeadSafe({
  htmlAttrs: {
    lang: locale.value,
  },
})

// Lifecycle hooks
onBeforeUnmount(() => {
  const unlisten = (promise: Promise<() => void>) => promise.then(unlisten => unlisten())

  unlisten(unlistenUserSettings)
  unlisten(unlistenGameChanged)
  unlisten(unlistenGameStatus)
})
</script>
