<template>
  <app-modal v-model:open="open" title="Rename group">
    <form id="rename-group" class="flex flex-col gap-1.5" @submit.prevent="submit">
      <app-input v-model="name" label="Name" />
      <p v-if="nameError && name" class="m-0 text-[13px] text-danger-fg">
        {{ nameError }}
      </p>
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button type="submit" form="rename-group" :disabled="!!nameError" :loading="isLoading">
        Rename
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ groupId: string }>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const { toast } = useToast()

const name = ref('')
const isLoading = ref(false)

const group = computed(() => gameStore.getGroups.find(g => g.id === props.groupId) ?? null)
const nameError = computed(() => groupNameError(name.value, gameStore.getGroups, group.value?.id))

watch(open, (open) => {
  if (open)
    name.value = group.value?.name ?? ''
})

async function submit() {
  if (nameError.value || !group.value)
    return
  const newName = name.value.trim()
  if (newName === group.value.name) {
    open.value = false
    return
  }
  isLoading.value = true
  try {
    await useTauriInvoke('rename_group', { gameId: gameStore.selectedGame, groupId: group.value.id, newName })
    await gameStore.fetchGame()
    open.value = false
    toast(`Renamed to “${newName}”`)
  }
  catch (err) {
    console.error('Failed to rename group:', err)
    toast('Couldn’t rename the group')
  }
  finally {
    isLoading.value = false
  }
}
</script>
