<template>
  <div class="p-6 flex flex-col gap-[18px] max-w-[860px]">
    <div>
      <h1 class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
        Settings
      </h1>
      <p class="mt-1 text-muted">
        Changes are saved as you make them.
      </p>
    </div>

    <section class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3.5">
      <h2 class="m-0 text-base font-semibold">
        Steam
      </h2>
      <app-input v-model="steam.steamPath" label="Steam folder" mono @change="saveSteam">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(steam, 'steamPath', saveSteam)">
            Browse…
          </app-button>
        </template>
      </app-input>
      <app-input v-model="steam.steamLibraryPath" label="Steam library" mono @change="saveSteam">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(steam, 'steamLibraryPath', saveSteam)">
            Browse…
          </app-button>
        </template>
      </app-input>
    </section>

    <section v-if="gameStore.selectedGame" class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3.5">
      <div class="flex items-center gap-3">
        <game-chip :game-id="gameStore.selectedGame" class="size-9" />
        <h2 class="m-0 text-base font-semibold flex-1">
          {{ gameName }}
        </h2>
        <app-checkbox
          :model-value="isDefaultGame"
          label="Default game"
          class="text-[13px]"
          :disabled="isDefaultGame"
          @update:model-value="setDefaultGame"
        />
      </div>
      <app-input v-model="game.gamePath" mono @change="saveGame">
        <template #label>
          Game folder <span class="text-faint">(required)</span>
        </template>
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'gamePath', saveGame)">
            Browse…
          </app-button>
        </template>
      </app-input>
      <p v-if="gameError" class="-mt-2 mb-0 text-[13px] text-danger-fg">
        {{ gameError }}
      </p>
      <app-input v-model="game.savesPath" label="Saves folder" mono @change="saveGame">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'savesPath', saveGame)">
            Browse…
          </app-button>
        </template>
      </app-input>
      <app-input v-model="game.modsPath" label="Local mods folder" mono @change="saveGame">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'modsPath', saveGame)">
            Browse…
          </app-button>
        </template>
      </app-input>
    </section>

    <section class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3">
      <h2 class="m-0 text-base font-semibold">
        Display
      </h2>
      <app-checkbox
        :model-value="display.showFileNames.value"
        class="!items-start [&>button]:mt-0.5"
        @update:model-value="setShowFileNames(!display.showFileNames.value)"
      >
        <template #label>
          <span class="flex-col !items-start">
            <span class="block">Show file names instead of display names</span>
            <span class="block text-[13px] text-muted-2">For example <span class="font-mono">zzz_ui_tweaks.pack</span> instead of “UI Tweaks”.</span>
          </span>
        </template>
      </app-checkbox>
    </section>
  </div>
</template>

<script setup lang="ts">
import { open as openDialog } from '@tauri-apps/plugin-dialog'

interface SteamForm {
  steamPath: string
  steamLibraryPath: string
}

interface GameForm {
  gamePath: string
  savesPath: string
  modsPath: string
}

const gameStore = useGameStore()
const settingsStore = useSettingsStore()
const display = useModDisplay()
const { t } = useI18n()
const { toast } = useToast()

const steam = ref<SteamForm>({ steamPath: '', steamLibraryPath: '' })
const game = ref<GameForm>({ gamePath: '', savesPath: '', modsPath: '' })
const gameError = ref('')

const gameName = computed(() => gameStore.selectedGame
  ? t(`games.${gameStore.selectedGame}`)
  : '')
const isDefaultGame = computed(() => settingsStore.settings?.defaultGame === gameStore.selectedGame)

watch(() => settingsStore.settings, (settings) => {
  steam.value = {
    steamPath: settings?.steamPath ?? '',
    steamLibraryPath: settings?.steamLibraryPath ?? '',
  }
}, { immediate: true })

watch(() => gameStore.currentGame, (current) => {
  game.value = {
    gamePath: current?.gamePath ?? '',
    savesPath: current?.savesPath ?? '',
    modsPath: current?.modsPath ?? '',
  }
}, { immediate: true })

async function browse<T extends object>(form: Ref<T> | T, field: keyof T, save: () => Promise<void>) {
  try {
    const selected = await openDialog({ multiple: false, directory: true })
    if (!selected)
      return
    const target = isRef(form)
      ? form.value
      : form
    ;(target as Record<keyof T, string>)[field] = selected
    if (field === 'gamePath' && !game.value.modsPath)
      game.value.modsPath = selected
    await save()
  }
  catch (error) {
    console.error('Failed to pick a folder:', error)
  }
}

async function saveSteam() {
  try {
    await useTauriInvoke('update_settings', {
      payload: {
        steamPath: steam.value.steamPath.trim() || null,
        steamLibraryPath: steam.value.steamLibraryPath.trim() || null,
      },
    })
    toast('Steam folders saved')
  }
  catch (error) {
    console.error('Failed to save Steam settings:', error)
    toast('Couldn’t save the Steam folders')
  }
}

async function saveGame() {
  const gamePath = game.value.gamePath.trim()
  if (!gamePath) {
    gameError.value = 'The game folder is required.'
    return
  }
  gameError.value = ''

  try {
    await useTauriInvoke('update_game', {
      gameId: gameStore.selectedGame,
      payload: {
        gamePath,
        savesPath: game.value.savesPath.trim() || null,
        modsPath: game.value.modsPath.trim() || gamePath,
      },
    })
    await gameStore.fetchGame()
    toast('Game folders saved')
  }
  catch (error) {
    console.error('Failed to save game settings:', error)
    toast('Couldn’t save the game folders')
  }
}

async function setDefaultGame() {
  try {
    await useTauriInvoke('set_default_game', { gameId: gameStore.selectedGame })
  }
  catch (error) {
    console.error('Failed to set the default game:', error)
    toast('Couldn’t set the default game')
  }
}

async function setShowFileNames(value: boolean) {
  const previous = settingsStore.settings
  settingsStore.setSettings({ ...previous, invertModNames: value })
  try {
    await useTauriInvoke('set_invert_mod_names', { invert: value })
  }
  catch (error) {
    console.error('Failed to update the display setting:', error)
    settingsStore.setSettings(previous)
  }
}
</script>
