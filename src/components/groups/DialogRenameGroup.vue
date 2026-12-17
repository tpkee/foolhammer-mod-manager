<template>
  <app-modal v-model:open="open" :title="$t('dialogs.renameGroup.title')">
    <form id="rename-group" class="flex flex-col gap-1.5" @submit.prevent="submit">
      <app-input v-model="name" :label="$t('common.name')" />
      <p v-if="nameError && name" class="m-0 text-[13px] text-danger-fg">
        {{ nameError }}
      </p>
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button type="submit" form="rename-group" :disabled="!!nameError" :loading="isLoading">
        {{ $t('common.rename') }}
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
const { mutateAsync: renameGroup } = useRenameGroup()

const name = ref('')
const isLoading = ref(false)

const group = computed(() => currentGame.groups.find(g => g.id === props.groupId) ?? null)
const nameError = computed(() => {
  const key = groupNameError(name.value, currentGame.groups, group.value?.id)
  return key
    ? t(key)
    : ''
})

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
    await renameGroup({ gameId: currentGame.gameId, groupId: group.value.id, name: newName })
    open.value = false
    toast(t('toasts.renamed', { name: newName }))
  }
  catch (err) {
    console.error('Failed to rename group:', err)
    toast(t('dialogs.renameGroup.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
