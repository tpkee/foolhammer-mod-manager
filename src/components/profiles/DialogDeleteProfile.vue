<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.deleteProfile.title', { name: current?.name ?? '' })"
    :description="$t('dialogs.deleteProfile.description')"
  >
    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button class="!bg-danger-solid" :loading="isLoading" @click="submit">
        {{ $t('dialogs.deleteProfile.submit') }}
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
const { mutateAsync: deleteProfile } = useDeleteProfile()
const { mutateAsync: setDefaultProfile } = useSetDefaultProfile()

const isLoading = ref(false)

const current = computed(() => currentGame.profiles.find(p => p.id === props.profileId) ?? null)

async function submit() {
  const profile = current.value
  if (!profile)
    return
  const rest = currentGame.profiles.filter(p => p.id !== profile.id)
  const wasActive = profile.id === currentGame.profileId
  const next = rest.find(p => p.id === currentGame.game?.defaultProfile) ?? rest[0]

  const gameId = currentGame.gameId

  isLoading.value = true
  try {
    await deleteProfile({ gameId, profileId: profile.id })
    // Keep a default: hand it to the profile we switch to (or the first one left)
    if (currentGame.game?.defaultProfile === profile.id && next)
      await setDefaultProfile({ gameId, profileId: next.id })
    // Only a deleted active profile moves the selection (and drops its unsaved edits)
    if (wasActive)
      currentGame.setProfile(next?.id ?? null)
    open.value = false
    toast(t('dialogs.deleteProfile.success'))
  }
  catch (err) {
    console.error('Failed to delete profile:', err)
    toast(t('dialogs.deleteProfile.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
