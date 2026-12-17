<template>
  <div class="p-6 flex flex-col gap-[18px] max-w-[860px]">
    <div>
      <h1 class="m-0 text-[22px] font-semibold tracking-[-0.01em]">
        {{ $t('settings.title') }}
      </h1>
      <p class="mt-1 text-muted">
        {{ $t('settings.subtitle') }}
      </p>
    </div>

    <section class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3.5">
      <h2 class="m-0 text-base font-semibold">
        {{ $t('settings.steam.title') }}
      </h2>
      <app-input v-model="steam.steamPath" :label="$t('settings.steam.folder')" :placeholder="settings?.detectedSteamPath ?? $t('settings.steam.notDetected')" mono @change="saveSteam">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(steam, 'steamPath', saveSteam)">
            {{ $t('common.browse') }}
          </app-button>
        </template>
      </app-input>
      <app-input v-model="steam.steamLibraryPath" :label="$t('settings.steam.library')" :placeholder="settings?.detectedSteamLibraryPath ?? $t('settings.steam.notDetected')" mono @change="saveSteam">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(steam, 'steamLibraryPath', saveSteam)">
            {{ $t('common.browse') }}
          </app-button>
        </template>
      </app-input>
    </section>

    <section v-if="currentGame.gameId" class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3.5">
      <div class="flex items-center gap-3">
        <game-chip :game-id="currentGame.gameId" class="size-9" />
        <h2 class="m-0 text-base font-semibold flex-1">
          {{ gameName }}
        </h2>
        <app-checkbox
          :model-value="isDefaultGame"
          :label="$t('settings.game.default')"
          class="text-[13px]"
          :disabled="isDefaultGame"
          @update:model-value="setDefaultGame"
        />
      </div>
      <app-input v-model="game.gamePath" mono @change="saveGame">
        <template #label>
          {{ $t('settings.game.folder') }} <span class="text-faint">{{ $t('settings.game.required') }}</span>
        </template>
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'gamePath', saveGame)">
            {{ $t('common.browse') }}
          </app-button>
        </template>
      </app-input>
      <p v-if="gameError" class="-mt-2 mb-0 text-[13px] text-danger-fg">
        {{ gameError }}
      </p>
      <app-input v-model="game.savesPath" :label="$t('settings.game.saves')" mono @change="saveGame">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'savesPath', saveGame)">
            {{ $t('common.browse') }}
          </app-button>
        </template>
      </app-input>
      <app-input v-model="game.modsPath" :label="$t('settings.game.mods')" mono @change="saveGame">
        <template #trailing>
          <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal" @click="browse(game, 'modsPath', saveGame)">
            {{ $t('common.browse') }}
          </app-button>
        </template>
      </app-input>
    </section>

    <section class="border border-line rounded-[14px] bg-rail p-5 flex flex-col gap-3">
      <h2 class="m-0 text-base font-semibold">
        {{ $t('settings.display.title') }}
      </h2>
      <app-checkbox
        :model-value="display.showFileNames.value"
        class="!items-start [&>button]:mt-0.5"
        @update:model-value="setShowFileNames(!display.showFileNames.value)"
      >
        <template #label>
          <span class="flex-col !items-start">
            <span class="block">{{ $t('settings.display.showFileNames') }}</span>
            <i18n-t keypath="settings.display.showFileNamesHint" tag="span" class="block text-[13px] text-muted-2" scope="global">
              <template #file>
                <span class="font-mono">zzz_ui_tweaks.pack</span>
              </template>
            </i18n-t>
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

const currentGame = useCurrentGameStore()
const { data: settings } = useSettings()
const { mutateAsync: updateSettings } = useUpdateSettings()
const { mutateAsync: updateGame } = useUpdateGame()
const { mutateAsync: reopenGame } = useReopenGame()
const { mutateAsync: saveDefaultGame } = useSetDefaultGame()
const { mutateAsync: setInvertModNames } = useSetInvertModNames()
const display = useModDisplay()
const { t } = useI18n()
const { toast } = useToastStore()

const steam = ref<SteamForm>({ steamPath: '', steamLibraryPath: '' })
const game = ref<GameForm>({ gamePath: '', savesPath: '', modsPath: '' })
const gameError = ref('')

const gameName = computed(() => t(`games.${currentGame.gameId}`))
const isDefaultGame = computed(() => settings.value?.defaultGame === currentGame.gameId)

watch(() => settings.value, (settings) => {
  steam.value = {
    steamPath: settings?.steamPath ?? '',
    steamLibraryPath: settings?.steamLibraryPath ?? '',
  }
}, { immediate: true })

watch(() => currentGame.game, (current) => {
  game.value = {
    gamePath: current?.gamePath ?? '',
    savesPath: current?.savesPath ?? '',
    modsPath: current?.modsPath ?? '',
  }
}, { immediate: true })

async function browse<T extends object>(form: Ref<T> | T, field: keyof T, save: () => Promise<void>) {
  const target = (isRef(form)
    ? form.value
    : form) as Record<keyof T, string>
  try {
    // Starts in the folder already set, when there is one
    const selected = await openDialog({ multiple: false, directory: true, defaultPath: target[field] || undefined })
    if (!selected)
      return
    target[field] = selected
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
    await updateSettings({
      steamPath: steam.value.steamPath.trim() || null,
      steamLibraryPath: steam.value.steamLibraryPath.trim() || null,
    })
    // The Steam folders decide where the game and its Workshop mods are found
    if (currentGame.gameId)
      await reopenGame(currentGame.gameId).catch(() => {})
    toast(t('settings.toasts.steamSaved'))
  }
  catch (error) {
    console.error('Failed to save Steam settings:', error)
    toast(t('settings.toasts.steamError'))
  }
}

async function saveGame() {
  const gamePath = game.value.gamePath.trim()
  if (!gamePath) {
    gameError.value = t('settings.game.folderRequired')
    return
  }
  gameError.value = ''
  const gameId = currentGame.gameId

  try {
    await updateGame({
      gameId,
      payload: {
        gamePath,
        savesPath: game.value.savesPath.trim() || null,
        modsPath: game.value.modsPath.trim() || gamePath,
      },
    })
    toast(t('settings.toasts.gameSaved'))
  }
  catch (error) {
    console.error('Failed to save game settings:', error)
    toast(t('settings.toasts.gameError'))
  }
}

async function setDefaultGame() {
  try {
    if (currentGame.gameId)
      await saveDefaultGame(currentGame.gameId)
  }
  catch (error) {
    console.error('Failed to set the default game:', error)
    toast(t('settings.toasts.defaultGameError'))
  }
}

async function setShowFileNames(value: boolean) {
  try {
    await setInvertModNames(value)
  }
  catch (error) {
    console.error('Failed to update the display setting:', error)
  }
}
</script>
