<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.mergeProfile.title')"
    :description="$t('dialogs.mergeProfile.description', { name: current?.name ?? $t('dialogs.mergeProfile.thisProfile') })"
  >
    <div class="flex flex-col gap-1.5">
      <app-checkbox
        v-for="option in options"
        :key="option.id"
        v-model="picked"
        :value="option.id"
        class="px-2.5 py-2 border border-line-2 rounded-lg"
      >
        <template #label>
          <span class="flex-1">{{ option.name }}</span>
          <span class="text-xs text-muted-2">{{ option.meta }}</span>
        </template>
      </app-checkbox>
    </div>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button :disabled="!picked.length" @click="submit">
        {{ $t('dialogs.mergeProfile.submit') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const { toast } = useToastStore()
const readProfile = useProfileReader()

const picked = ref<string[]>([])

const current = computed(() => currentGame.profile)

const options = computed(() => {
  const have = new Set(draft.working.mods.map(m => m.name))
  return currentGame.profiles
    .filter(p => p.id !== current.value?.id)
    .map((p) => {
      const added = p.mods.filter(name => !have.has(name)).length
      return {
        id: p.id,
        name: p.name,
        meta: added
          ? t('dialogs.mergeProfile.added', { count: added })
          : t('dialogs.mergeProfile.nothingNew'),
      }
    })
})

watch(open, (open) => {
  if (open)
    picked.value = []
})

/** Adds the picked profiles' mods, in their load order, to the draft. */
async function submit() {
  const gameId = currentGame.gameId
  const ids = currentGame.profiles
    .map(p => p.id)
    .filter(id => picked.value.includes(id))
  try {
    const profiles = await Promise.all(ids.map(profileId => readProfile(gameId, profileId)))
    const names: string[] = []
    for (const profile of profiles) {
      for (const mod of profile.mods) {
        if (!names.includes(mod.name))
          names.push(mod.name)
      }
    }
    draft.addMods(names)
    open.value = false
  }
  catch (error) {
    console.error('Failed to read the profiles to merge:', error)
    toast(t('toasts.gameLoadError'))
  }
}
</script>
