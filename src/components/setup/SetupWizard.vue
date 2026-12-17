<template>
  <div class="flex-1 min-h-screen flex items-center justify-center px-5 py-10 box-border">
    <section
      :aria-label="$t('setup.label')"
      class="w-full max-w-[820px] flex flex-wrap border border-line rounded-[18px] overflow-hidden bg-card"
    >
      <!-- Step rail -->
      <div class="flex-[1_1_200px] max-w-[250px] bg-rail px-[22px] py-7 border-r border-line flex flex-col gap-7 box-border">
        <div class="flex items-center gap-2.5">
          <img src="/app-icon.png" alt="" class="size-7 rounded-lg">
          <span class="font-semibold text-[15px] leading-tight">{{ $t('app.name') }}</span>
        </div>
        <ol class="list-none m-0 p-0 flex flex-col gap-[18px]">
          <li
            v-for="(item, index) in steps"
            :key="item"
            class="flex gap-3 items-start"
            :aria-current="index === step ? 'step' : undefined"
          >
            <span
              class="size-[26px] rounded-full grid place-items-center text-xs font-semibold shrink-0"
              :class="index < step
                ? 'bg-ok-line text-ok-fg'
                : index === step
                  ? 'bg-accent text-white'
                  : 'bg-chip-2 text-muted-2'"
            >
              <IconMiCheck v-if="index < step" class="size-3.5" aria-hidden="true" />
              <template v-else>{{ index + 1 }}</template>
            </span>
            <span>
              <span class="block font-semibold" :class="index <= step ? 'text-fg' : 'text-muted-2'">
                {{ $t(`setup.steps.${item}.label`) }}
              </span>
              <span class="block text-xs text-muted-2">{{ $t(`setup.steps.${item}.hint`) }}</span>
            </span>
          </li>
        </ol>
      </div>

      <!-- Step body -->
      <form class="flex-[999_1_380px] min-w-0 p-8 flex flex-col gap-5 box-border" @submit.prevent="next">
        <div>
          <p class="mt-0 mb-1.5 text-xs font-semibold tracking-[.06em] uppercase text-accent-fg">
            {{ $t('setup.stepOf', { current: step + 1, total: steps.length }) }}
          </p>
          <h1 ref="heading" tabindex="-1" class="m-0 text-2xl font-semibold tracking-[-0.01em] outline-none">
            {{ $t(`setup.${steps[step]}.title`) }}
          </h1>
          <p class="mt-1.5 mb-0 text-muted">
            {{ subtitle }}
          </p>
        </div>

        <!-- Step 1: Steam -->
        <div v-if="step === 0" class="flex flex-col gap-3.5 p-4 border border-line rounded-xl bg-rail">
          <p v-if="steamDetected" class="m-0 flex items-center gap-2 text-ok-fg text-[13px] font-medium">
            <IconMiCheck class="size-4" aria-hidden="true" />
            {{ $t('setup.steam.found') }}
          </p>
          <p v-else class="m-0 text-[13px] font-medium text-danger-fg">
            {{ $t('setup.steam.notFound') }}
          </p>
          <app-input v-model="steam.steamPath" :label="$t('setup.steam.folder')" :placeholder="$t('settings.steam.notDetected')" mono>
            <template #trailing>
              <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal !border-field" @click="browse(steam, 'steamPath')">
                {{ $t('common.browse') }}
              </app-button>
            </template>
          </app-input>
          <app-input v-model="steam.steamLibraryPath" :label="$t('setup.steam.library')" :placeholder="$t('settings.steam.notDetected')" mono>
            <template #trailing>
              <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal !border-field" @click="browse(steam, 'steamLibraryPath')">
                {{ $t('common.browse') }}
              </app-button>
            </template>
          </app-input>
        </div>

        <!-- Step 2: Game folders -->
        <template v-else-if="step === 1">
          <DropdownMenuRoot v-if="games.length > 1">
            <DropdownMenuTrigger
              :disabled="isLoading"
              class="w-full flex items-center gap-3 p-3.5 border border-line rounded-xl bg-rail text-left hover:enabled:bg-hover data-[state=open]:bg-hover data-[state=open]:border-accent"
            >
              <setup-game-card-content :game-id="currentGame.gameId" :name="gameName" :installed="isInstalled" :details="modsFoundText">
                <IconMiChevronDown class="size-4 text-muted-2" aria-hidden="true" />
              </setup-game-card-content>
            </DropdownMenuTrigger>
            <DropdownMenuPortal>
              <DropdownMenuContent
                class="z-50 w-(--reka-dropdown-menu-trigger-width) max-h-(--reka-dropdown-menu-content-available-height) overflow-y-auto p-1.5 bg-menu border border-line-3 rounded-xl shadow-menu animate-fade"
                :side-offset="6"
                :collision-padding="8"
                align="start"
              >
                <DropdownMenuItem
                  v-for="item in games"
                  :key="item.id"
                  class="flex items-center gap-2.5 px-2.5 py-2 rounded-lg outline-none cursor-pointer data-highlighted:bg-hover"
                  @select="selectGame(item.id)"
                >
                  <game-chip :game-id="item.id" class="size-7" />
                  <span class="flex-1 min-w-0 truncate" :class="{ 'font-semibold': item.id === currentGame.gameId }">{{ item.name }}</span>
                  <span class="text-xs" :class="item.installed ? 'text-ok-fg' : 'text-muted-2'">
                    {{ item.installed ? $t('setup.game.installed') : $t('setup.game.notFound') }}
                  </span>
                  <IconMiCheck v-if="item.id === currentGame.gameId" class="size-4 text-accent-fg" aria-hidden="true" />
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenuPortal>
          </DropdownMenuRoot>
          <div v-else class="flex items-center gap-3 p-3.5 border border-line rounded-xl bg-rail">
            <setup-game-card-content :game-id="currentGame.gameId" :name="gameName" :installed="isInstalled" :details="modsFoundText" />
          </div>
          <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-1.5">
              <app-input v-model="game.gamePath" :label="$t('setup.game.folder')" mono :aria-invalid="!!gameError || undefined">
                <template #trailing>
                  <app-button variant="secondary" class="!rounded-lg !py-2 !px-3 !text-fg !font-normal !border-field" @click="browse(game, 'gamePath')">
                    {{ $t('common.browse') }}
                  </app-button>
                </template>
              </app-input>
              <p v-if="gameError" class="m-0 text-[13px] text-danger-fg">
                {{ gameError }}
              </p>
            </div>
            <app-input v-model="game.savesPath" :label="$t('setup.game.saves')" mono />
            <app-input v-model="game.modsPath" :label="$t('setup.game.mods')" mono />
          </div>
        </template>

        <!-- Step 3: First profile -->
        <template v-else>
          <div class="flex flex-col gap-1.5">
            <app-input v-model="profile.name" :label="$t('setup.profile.name')" :placeholder="$t('setup.profile.placeholder')" @input="nameTouched = true" />
            <p v-if="shownNameError" class="m-0 text-[13px] text-danger-fg">
              {{ shownNameError }}
            </p>
          </div>
          <fieldset class="border-0 m-0 p-0 flex flex-col gap-2.5">
            <legend class="text-[13px] text-fg-2 mb-2 p-0">
              {{ $t('setup.profile.startWith') }}
            </legend>
            <label
              v-for="option in startOptions"
              :key="option.value"
              class="flex gap-3 items-start p-3.5 border rounded-xl cursor-pointer"
              :class="profile.startWith === option.value ? 'border-accent bg-row-sel' : 'border-field'"
            >
              <input v-model="profile.startWith" type="radio" name="setup-start-with" :value="option.value" class="size-4 m-0 mt-0.5 shrink-0">
              <span>
                <span class="block font-semibold">{{ option.label }}</span>
                <span class="block text-[13px] text-muted">{{ option.hint }}</span>
              </span>
            </label>
          </fieldset>
        </template>

        <div class="flex gap-2.5 justify-end mt-auto pt-2">
          <app-button v-if="step > 0" variant="secondary" class="!border-field !px-4 !py-2.5" :disabled="isLoading" @click="back">
            {{ $t('setup.back') }}
          </app-button>
          <app-button type="submit" class="!px-[18px] !py-2.5" :loading="isLoading" :disabled="step === lastStep && !!nameError">
            {{ step === lastStep ? $t('setup.finish') : $t('setup.continue') }}
          </app-button>
        </div>
      </form>
    </section>
  </div>
</template>

<script lang="ts" setup>
import { open as openDialog } from '@tauri-apps/plugin-dialog'

type StartWith = 'all' | 'empty'

/** Name the backend gives the profile it creates with a new game store. */
const AUTO_PROFILE_NAME = 'Default'

// Stores
const currentGame = useCurrentGameStore()
const { data: settings } = useSettings()
const { mutateAsync: updateSettings } = useUpdateSettings()
const { mutateAsync: updateGame } = useUpdateGame()
const { mutateAsync: reopenGame } = useReopenGame()
const { mutateAsync: setSetupStep } = useSetSetupStep()
const { mutateAsync: setDefaultGame } = useSetDefaultGame()
const { mutateAsync: completeSetup } = useCompleteSetup()
const { mutateAsync: renameProfile } = useRenameProfile()
const { mutateAsync: saveProfile } = useSaveProfile()
const { mutateAsync: setDefaultProfile } = useSetDefaultProfile()
const { mutateAsync: createProfile } = useCreateProfile()
const tourStore = useTourStore()

// Reactive state
const { t } = useI18n()
const { toast } = useToastStore()

const steps = ['steam', 'game', 'profile'] as const
const lastStep = steps.length - 1
// Resume where an unfinished setup stopped
const step = ref(Math.min(Math.max(0, settings.value?.setupStep ?? 0), lastStep))
const isLoading = ref(false)
const heading = useTemplateRef<HTMLHeadingElement>('heading')

const steam = ref({ steamPath: '', steamLibraryPath: '' })
const game = ref({ gamePath: '', savesPath: '', modsPath: '' })
const gameError = ref('')
const profile = ref<{ name: string, startWith: StartWith }>({
  name: t('setup.profile.defaultName'),
  startWith: 'all',
})
const nameTouched = ref(false)

// Fetching
const supportedQuery = useSupportedGames()
const installedQuery = useInstalledGames()
await Promise.all([
  supportedQuery.suspense(),
  installedQuery.suspense(),
]).catch(() => {})
const supportedGames = computed(() => supportedQuery.data.value ?? [])
const installedGames = computed(() => installedQuery.data.value ?? [])

// Computed
const steamDetected = computed(() => !!(settings.value?.steamPath || settings.value?.detectedSteamPath))

const gameName = computed(() => t(`games.${currentGame.gameId}`))

const isInstalled = computed(() => !!currentGame.game?.gamePath)

const modCounts = computed(() => {
  const mods = currentGame.packs
  const workshop = mods.filter(mod => mod.fromSteamWorkshop).length
  return { total: mods.length, workshop, local: mods.length - workshop }
})

const games = computed(() => supportedGames.value.map(id => ({
  id,
  name: t(`games.${id}`),
  installed: installedGames.value.includes(id) || (id === currentGame.gameId && isInstalled.value),
})))

const subtitle = computed(() => steps[step.value] === 'game' && games.value.length > 1
  ? t('setup.game.subtitlePick')
  : t(`setup.${steps[step.value]}.subtitle`))

const modsFoundText = computed(() => t('setup.game.modsFound', { count: modCounts.value.total, workshop: modCounts.value.workshop, local: modCounts.value.local }, modCounts.value.total))

/** The profile the backend made for a fresh game, reused so the user doesn't end up with two. */
const autoProfile = computed(() => {
  const profiles = currentGame.profiles
  return profiles.length === 1 && profiles[0]?.name === AUTO_PROFILE_NAME
    ? profiles[0]
    : null
})

const nameError = computed(() => {
  const key = profileNameError(profile.value.name, currentGame.profiles, autoProfile.value?.id)
  return key
    ? t(key)
    : ''
})
const shownNameError = computed(() => nameTouched.value
  ? nameError.value
  : '')

const startOptions = computed(() => [
  {
    value: 'all' as const,
    label: t('setup.profile.all', { count: modCounts.value.total }, modCounts.value.total),
    hint: t('setup.profile.allHint'),
  },
  {
    value: 'empty' as const,
    label: t('setup.profile.empty'),
    hint: t('setup.profile.emptyHint'),
  },
])

// Watchers
watch(() => settings.value, (settings) => {
  steam.value = {
    steamPath: settings?.steamPath ?? settings?.detectedSteamPath ?? '',
    steamLibraryPath: settings?.steamLibraryPath ?? settings?.detectedSteamLibraryPath ?? '',
  }
}, { immediate: true })

watch(() => currentGame.game, (current) => {
  game.value = {
    gamePath: current?.gamePath ?? '',
    savesPath: current?.savesPath ?? '',
    modsPath: current?.modsPath ?? '',
  }
}, { immediate: true })

watch(step, (value) => {
  setSetupStep(value)
    .catch(error => console.error('Failed to save the setup step:', error))
  nextTick(() => heading.value?.focus())
})

// Start on an installed game when the default one isn't installed
const firstInstalled = installedGames.value[0]
if (firstInstalled && !installedGames.value.includes(currentGame.gameId))
  currentGame.setGameId(firstInstalled)

// Methods
function selectGame(gameId: string) {
  gameError.value = ''
  currentGame.setGameId(gameId)
}

/** `form` is the unwrapped (reactive) form object, as templates pass it. */
async function browse<T extends Record<string, string>>(form: T, field: keyof T) {
  try {
    // Starts in the folder already set, when there is one
    const selected = await openDialog({ multiple: false, directory: true, defaultPath: form[field] || undefined })
    if (selected)
      form[field] = selected as T[keyof T]
  }
  catch (error) {
    console.error('Failed to pick a folder:', error)
  }
}

/** Keeps auto-detection on when the user leaves the detected path as is. */
function steamOverride(value: string, detected: Nullable<string> | undefined) {
  const trimmed = value.trim()
  return !trimmed || trimmed === detected
    ? null
    : trimmed
}

async function saveSteam() {
  const current = settings.value
  try {
    await updateSettings({
      steamPath: steamOverride(steam.value.steamPath, current?.detectedSteamPath),
      steamLibraryPath: steamOverride(steam.value.steamLibraryPath, current?.detectedSteamLibraryPath),
    })
  }
  catch (error) {
    console.error('Failed to save Steam settings:', error)
    toast(t('setup.toasts.steamError'))
    return false
  }

  // The Steam folders decide where the game is detected
  await reopenGame(currentGame.gameId).catch(() => {})
  return true
}

async function saveGame() {
  const gamePath = game.value.gamePath.trim()
  if (!gamePath) {
    gameError.value = t('settings.game.folderRequired')
    return false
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
    return true
  }
  catch (error) {
    console.error('Failed to save game settings:', error)
    toast(t('setup.toasts.gameError'))
    return false
  }
}

async function createFirstProfile() {
  const gameId = currentGame.gameId
  const name = profile.value.name.trim()
  const mods = profile.value.startWith === 'all'
    ? currentGame.packs.map(mod => ({
        name: mod.name,
        enabled: true,
      }))
    : []

  let profileId = autoProfile.value?.id
  if (profileId) {
    if (name !== autoProfile.value?.name)
      await renameProfile({ gameId, profileId, name })
    await saveProfile({
      gameId,
      profileId,
      edits: { manualMode: false, groups: [], mods },
    })
    await setDefaultProfile({ gameId, profileId })
  }
  else {
    const created = await createProfile({
      gameId,
      name,
      makeDefault: true,
      mods: mods.map((mod, i) => ({ ...mod, order: i + 1 })),
    })
    profileId = created.id
  }

  currentGame.setProfile(profileId)
}

async function finish() {
  nameTouched.value = true
  if (nameError.value)
    return false

  try {
    await createFirstProfile()
    if (currentGame.gameId)
      await setDefaultGame(currentGame.gameId)
    await completeSetup()
    await navigateTo('/')
    // Setup is done: now it's the tour's turn
    if (!tourStore.seen && !tourStore.active)
      await tourStore.start()
    return true
  }
  catch (error) {
    console.error('Failed to finish setup:', error)
    toast(t('setup.toasts.finishError'))
    return false
  }
}

async function next() {
  if (isLoading.value)
    return
  isLoading.value = true

  try {
    const actions = [saveSteam, saveGame, finish]
    const ok = await actions[step.value]!()
    if (ok && step.value < lastStep)
      step.value++
  }
  finally {
    isLoading.value = false
  }
}

function back() {
  step.value = Math.max(0, step.value - 1)
}
</script>
