<template>
  <app-modal v-model:open="open" :title="$t('dialogs.renameProfile.title')">
    <form id="rename-profile" class="flex flex-col gap-1.5" @submit.prevent="submit">
      <app-input v-model="name" :label="$t('common.name')" />
      <p v-if="nameError && name" class="m-0 text-[13px] text-danger-fg">
        {{ nameError }}
      </p>
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button type="submit" form="rename-profile" :disabled="!!nameError" :loading="isLoading">
        {{ $t('common.rename') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ profileId: string }>()
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const { toast } = useToastStore()
const { mutateAsync: renameProfile } = useRenameProfile()

const name = ref('')
const isLoading = ref(false)

const target = computed(() => currentGame.profiles.find(p => p.id === props.profileId) ?? null)
const nameError = computed(() => {
  const key = profileNameError(name.value, currentGame.profiles, target.value?.id)
  return key
    ? t(key)
    : ''
})

watch(open, (open) => {
  if (open)
    name.value = target.value?.name ?? ''
})

async function submit() {
  const profile = target.value
  if (nameError.value || !profile)
    return
  const newName = name.value.trim()
  isLoading.value = true
  try {
    await renameProfile({ gameId: currentGame.gameId, profileId: profile.id, name: newName })
    open.value = false
    toast(t('toasts.renamed', { name: newName }))
  }
  catch (err) {
    console.error('Failed to rename profile:', err)
    toast(t('dialogs.renameProfile.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
