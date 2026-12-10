<template>
  <div data-tour="play" class="relative flex rounded-[10px]">
    <template v-if="runner.status === 'idle'">
      <button
        type="button"
        class="flex items-center gap-2 px-[18px] py-2.5 rounded-l-[10px] bg-accent text-white font-semibold hover:enabled:brightness-112"
        :disabled="!canPlay || draft.isSaving"
        @click="play()"
      >
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4.5v15a1 1 0 0 0 1.5.86l12-7.5a1 1 0 0 0 0-1.72l-12-7.5A1 1 0 0 0 7 4.5Z" /></svg>
        {{ draft.isDirty ? $t('playButton.saveAndPlay') : $t('playButton.play') }}
      </button>

      <PopoverRoot v-model:open="menuOpen">
        <PopoverTrigger
          class="p-2.5 rounded-r-[10px] border-l border-accent-edge bg-accent text-white grid place-items-center hover:enabled:brightness-112"
          :aria-label="$t('playButton.continueLabel')"
          :disabled="!canPlay"
        >
          <IconMiChevronDown class="size-4" />
        </PopoverTrigger>
        <PopoverPortal>
          <PopoverContent
            class="z-50 w-[340px] p-2 bg-menu border border-line-3 rounded-xl shadow-menu animate-fade"
            :side-offset="8"
            align="end"
          >
            <p class="mx-2 mt-1.5 mb-0.5 font-semibold">
              {{ $t('playButton.continueTitle') }}
            </p>
            <p class="mx-2 mb-2.5 text-xs text-muted-2">
              {{ $t('playButton.continueText', { name: gameStore.getProfile?.name }) }}
            </p>
            <app-input v-model="saveQuery" type="search" :label="$t('playButton.searchSaves')" sr-only-label :placeholder="$t('playButton.searchSaves')" class="mb-1.5" />
            <div class="max-h-80 overflow-y-auto">
              <button
                v-for="save in saves"
                :key="save.name"
                type="button"
                class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left hover:bg-hover"
                @click="play(save.name)"
              >
                <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#8A93A1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 4h11l3 3v13H5z" /><path d="M8 4v5h7V4" /></svg>
                <span class="flex-1 min-w-0">
                  <span class="block font-medium truncate">{{ save.name }}</span>
                  <span class="block text-xs text-muted-2">{{ formatWhen(save.lastAccessed ?? save.lastUpdated) }}</span>
                </span>
                <span v-if="save.name === latest" class="text-[11px] text-accent-soft">{{ $t('playButton.latest') }}</span>
              </button>
              <p v-if="!saves.length" class="m-2 text-[13px] text-muted-2">
                {{ gameStore.getSaves.length ? $t('playButton.noSavesMatch') : $t('playButton.noSaves') }}
              </p>
            </div>
          </PopoverContent>
        </PopoverPortal>
      </PopoverRoot>
    </template>

    <button
      v-else-if="runner.status === 'starting'"
      type="button"
      disabled
      class="flex items-center gap-2.5 px-[18px] py-2.5 rounded-[10px] bg-accent-busy text-accent-pale font-semibold !opacity-100"
    >
      <app-spinner class="size-4 animate-spin" />
      {{ $t('playButton.starting', { name: gameName }) }}
    </button>

    <div
      v-else
      role="status"
      class="flex items-center gap-2.5 py-[5px] pr-[5px] pl-3.5 border border-ok-line bg-ok-bg rounded-[10px]"
    >
      <span aria-hidden="true" class="size-2 rounded-full bg-ok" />
      <span class="text-[13px]"><strong>{{ $t('playButton.running') }}</strong> <span class="text-ok-soft">· {{ runner.runningWith }}</span></span>
      <app-button variant="secondary" size="sm" class="!py-1.5" @click="runner.stop()">
        {{ $t('playButton.stop') }}
      </app-button>
    </div>
  </div>
</template>

<script lang="ts" setup>
const gameStore = useGameStore()
const draft = useDraftStore()
const runner = useRunnerStore()
const { t } = useI18n()
const { toast } = useToast()

const menuOpen = ref(false)
const saveQuery = ref('')

const canPlay = computed(() => !!gameStore.selectedGame && !!gameStore.getProfile)
const gameName = computed(() => gameStore.selectedGame
  ? t(`games.${gameStore.selectedGame}`)
  : '')

const sortedSaves = computed(() => gameStore.getSaves.toSorted((a, b) =>
  timeOf(b.lastAccessed ?? b.lastUpdated) - timeOf(a.lastAccessed ?? a.lastUpdated)))

const latest = computed(() => sortedSaves.value[0]?.name)

const saves = computed(() => {
  const query = saveQuery.value.trim().toLowerCase()
  return query
    ? sortedSaves.value.filter(save => save.name.toLowerCase().includes(query))
    : sortedSaves.value
})

async function play(saveName?: string) {
  const gameId = gameStore.selectedGame
  const profile = gameStore.getProfile
  if (!gameId || !profile)
    return

  menuOpen.value = false
  try {
    if (draft.isDirty)
      await draft.save(t('playButton.savedLaunching'))
    await runner.start(gameId, profile.id, saveName ?? profile.name, saveName)
  }
  catch {
    toast(t('playButton.startError'))
  }
}

function timeOf(value: Nullable<string>) {
  return value
    ? new Date(value).getTime()
    : 0
}

function formatWhen(value: Nullable<string>) {
  if (!value)
    return ''
  const date = new Date(value)
  const time = date.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
  const today = new Date()
  const yesterday = new Date(today.getTime() - 86_400_000)
  if (date.toDateString() === today.toDateString())
    return t('dates.today', { time })
  if (date.toDateString() === yesterday.toDateString())
    return t('dates.yesterday', { time })
  return date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' })
}
</script>
