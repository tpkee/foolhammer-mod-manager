<template>
  <app-modal v-model:open="open" :width="560" :padded="false">
    <div class="px-5 pt-5 pb-3 flex flex-col gap-3 border-b border-line">
      <div class="flex items-center">
        <DialogTitle class="m-0 text-lg font-semibold flex-1">
          {{ group ? $t('dialogs.addMods.titleGroup', { name: group.name }) : $t('dialogs.addMods.titleProfile', { name: currentGame.profile?.name }) }}
        </DialogTitle>
        <DialogClose :aria-label="$t('common.close')" class="size-8 rounded-lg grid place-items-center text-muted-2 hover:bg-hover">
          <IconMiClose class="size-4" />
        </DialogClose>
      </div>
      <p class="m-0 text-[13px] text-muted">
        {{ group ? $t('dialogs.addMods.hintGroup') : $t('dialogs.addMods.hintProfile') }}
      </p>
      <app-input v-model="query" type="search" :label="$t('dialogs.addMods.search')" sr-only-label :placeholder="$t('dialogs.addMods.search')" />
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
          <span class="text-xs text-muted-2">{{ display.sourceLabel(pack) }}</span>
        </template>
      </app-checkbox>
      <p v-if="!available.length" class="my-6 mx-2.5 text-center text-muted-2">
        {{ query ? $t('dialogs.addMods.noMatch') : group ? $t('dialogs.addMods.allInGroup') : $t('dialogs.addMods.allInProfile') }}
      </p>
    </div>

    <div class="px-5 py-3.5 border-t border-line flex gap-2.5 justify-end">
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button :disabled="!picked.length" :loading="isLoading" @click="add">
        {{ picked.length ? $t('dialogs.addMods.submit', picked.length) : $t('mods.addMods') }}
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

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
const display = useModDisplay()
const { toast } = useToastStore()
const { mutateAsync: setGroupMods } = useSetGroupMods()

const query = ref('')
const picked = ref<string[]>([])

/** Set when adding to a group instead of the active profile. */
const group = computed(() => props.groupId
  ? currentGame.groups.find(g => g.id === props.groupId) ?? null
  : null)

const available = computed(() => {
  const have = new Set(group.value
    ? group.value.mods
    : draft.working.mods.map(m => m.name))
  const q = query.value.trim().toLowerCase()
  return currentGame.packs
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
    await setGroupMods({
      gameId: currentGame.gameId,
      groupId: group.value.id,
      mods: [
        ...group.value.mods,
        ...picked.value,
      ],
    })
    open.value = false
  }
  catch (err) {
    console.error('Failed to add mods to group:', err)
    toast(t('dialogs.addMods.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
