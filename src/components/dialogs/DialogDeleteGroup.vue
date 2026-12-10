<template>
  <app-modal
    v-model:open="open"
    :title="`Delete group “${group?.name ?? ''}”?`"
    description="Profiles keep the mods they already have. Only the group is removed."
  >
    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button class="!bg-danger-solid" :loading="isLoading" @click="submit">
        Delete group
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ groupId: string }>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const { toast } = useToast()

const isLoading = ref(false)

const group = computed(() => gameStore.getGroups.find(g => g.id === props.groupId))

async function submit() {
  if (!group.value)
    return
  isLoading.value = true
  try {
    await useTauriInvoke('delete_group', { gameId: gameStore.selectedGame, groupId: group.value.id })
    await gameStore.fetchGame()
    open.value = false
    await navigateTo('/groups')
    toast('Group deleted')
  }
  catch (err) {
    console.error('Failed to delete group:', err)
    toast('Couldn’t delete the group')
  }
  finally {
    isLoading.value = false
  }
}
</script>
