<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.deleteGroup.title', { name: group?.name ?? '' })"
    :description="$t('dialogs.deleteGroup.description')"
  >
    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button class="!bg-danger-solid" :loading="isLoading" @click="submit">
        {{ $t('dialogs.deleteGroup.submit') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ groupId: string }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const { toast } = useToastStore()
const { mutateAsync: deleteGroup } = useDeleteGroup()

const isLoading = ref(false)

const group = computed(() => currentGame.groups.find(g => g.id === props.groupId))

async function submit() {
  if (!group.value)
    return
  isLoading.value = true
  try {
    await deleteGroup({ gameId: currentGame.gameId, groupId: group.value.id })
    open.value = false
    await navigateTo('/groups')
    toast(t('dialogs.deleteGroup.success'))
  }
  catch (err) {
    console.error('Failed to delete group:', err)
    toast(t('dialogs.deleteGroup.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
