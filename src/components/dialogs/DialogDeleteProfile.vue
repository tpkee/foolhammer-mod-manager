<template>
  <app-modal
    v-model:open="open"
    :title="`Delete “${current?.name ?? ''}”?`"
    description="The profile and its load order will be removed. Your mods stay installed and other profiles aren’t affected. This can’t be undone."
  >
    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button class="!bg-danger-solid" :loading="isLoading" @click="submit">
        Delete profile
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ profileId: string }>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const { toast } = useToast()

const isLoading = ref(false)

const current = computed(() => gameStore.getProfiles.find(p => p.id === props.profileId) ?? null)

async function submit() {
  const profile = current.value
  if (!profile)
    return
  const rest = gameStore.getProfiles.filter(p => p.id !== profile.id)
  const wasActive = profile.id === gameStore.selectedProfile
  const next = rest.find(p => p.id === gameStore.currentGame?.defaultProfile) ?? rest[0]

  isLoading.value = true
  try {
    await useTauriInvoke('delete_profile', { gameId: gameStore.selectedGame, profileId: profile.id })
    // Keep a default: hand it to the profile we switch to (or the first one left)
    if (gameStore.currentGame?.defaultProfile === profile.id && next)
      await useTauriInvoke('set_default_profile', { gameId: gameStore.selectedGame, profileId: next.id })
    // Only a deleted active profile moves the selection (and drops its unsaved edits)
    if (wasActive)
      gameStore.setProfile(next?.id ?? null)
    await gameStore.fetchGame()
    open.value = false
    toast('Profile deleted')
  }
  catch (err) {
    console.error('Failed to delete profile:', err)
    toast('Couldn’t delete the profile')
  }
  finally {
    isLoading.value = false
  }
}
</script>
