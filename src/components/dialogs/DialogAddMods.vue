<template>
  <app-modal v-model:open="open" :width="560" :padded="false">
    <div class="px-5 pt-5 pb-3 flex flex-col gap-3 border-b border-line">
      <div class="flex items-center">
        <DialogTitle class="m-0 text-lg font-semibold flex-1">
          Add mods to {{ group ? `“${group.name}”` : gameStore.getProfile?.name }}
        </DialogTitle>
        <DialogClose aria-label="Close" class="size-8 rounded-lg grid place-items-center text-muted-2 hover:bg-hover">
          <IconMiClose class="size-4" />
        </DialogClose>
      </div>
      <p class="m-0 text-[13px] text-muted">
        {{ group
          ? 'Linked profiles get them too.'
          : 'Installed mods that aren’t in this profile yet. New Workshop subscriptions show up here on their own.' }}
      </p>
      <app-input v-model="query" type="search" label="Search installed mods" sr-only-label placeholder="Search installed mods" />
    </div>

    <div class="flex-1 overflow-y-auto px-3 py-2 max-h-[440px]">
      <app-checkbox
        v-for="pack in available"
        :key="pack.name"
        v-model="picked"
        :value="pack.name"
        class="!gap-3 p-2.5 rounded-[10px] hover:bg-row-hover"
      >
        <template #label>
          <span class="flex-1 min-w-0">
            <span class="block font-medium truncate">{{ display.title(pack.name) }}</span>
            <span class="block text-xs text-faint font-mono truncate">{{ pack.name }}</span>
          </span>
          <span class="text-xs text-muted-2">{{ display.source(pack) }}</span>
        </template>
      </app-checkbox>
      <p v-if="!available.length" class="my-6 mx-2.5 text-center text-muted-2">
        {{ query ? 'No installed mods match.' : `Every installed mod is already in this ${group ? 'group' : 'profile'}.` }}
      </p>
    </div>

    <div class="px-5 py-3.5 border-t border-line flex gap-2.5 justify-end">
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button :disabled="!picked.length" :loading="isLoading" @click="add">
        {{ picked.length ? `Add ${picked.length} ${picked.length === 1 ? 'mod' : 'mods'}` : 'Add mods' }}
      </app-button>
    </div>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{
  /** Adds to this group instead of the active profile. */
  groupId?: string
}>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const draft = useDraftStore()
const display = useModDisplay()
const { toast } = useToast()

const query = ref('')
const picked = ref<string[]>([])

/** Set when adding to a group instead of the active profile. */
const group = computed(() => props.groupId
  ? gameStore.getGroups.find(g => g.id === props.groupId) ?? null
  : null)

const available = computed(() => {
  const have = new Set(group.value
    ? group.value.mods
    : draft.working.mods.map(m => m.name))
  const q = query.value.trim().toLowerCase()
  return gameStore.getGameMods
    .filter(pack => !have.has(pack.name))
    .filter(pack => !q || pack.name.toLowerCase().includes(q) || (display.customName(pack.name) ?? '').toLowerCase().includes(q))
    .toSorted((a, b) => display.title(a.name).localeCompare(display.title(b.name)))
})

watch(open, (open) => {
  if (!open)
    return
  query.value = ''
  picked.value = []
})

const isLoading = ref(false)

/** Profile edits go to the draft; groups are changed right away. */
async function add() {
  if (!group.value) {
    draft.addMods(picked.value)
    open.value = false
    return
  }
  isLoading.value = true
  try {
    await useTauriInvoke('set_group_mods', {
      gameId: gameStore.selectedGame,
      groupId: group.value.id,
      mods: [
        ...group.value.mods,
        ...picked.value,
      ],
    })
    await gameStore.fetchGame()
    open.value = false
  }
  catch (err) {
    console.error('Failed to add mods to group:', err)
    toast('Couldn’t add the mods')
  }
  finally {
    isLoading.value = false
  }
}
</script>
