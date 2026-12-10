<template>
  <app-modal v-model:open="open" title="Rename profile">
    <form id="rename-profile" class="flex flex-col gap-1.5" @submit.prevent="submit">
      <app-input v-model="name" label="Name" />
      <p v-if="nameError && name" class="m-0 text-[13px] text-danger-fg">
        {{ nameError }}
      </p>
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button type="submit" form="rename-profile" :disabled="!!nameError" :loading="isLoading">
        Rename
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{ profileId: string }>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const { toast } = useToast()

const name = ref('')
const isLoading = ref(false)

const target = computed(() => gameStore.getProfiles.find(p => p.id === props.profileId) ?? null)
const nameError = computed(() => profileNameError(name.value, gameStore.getProfiles, target.value?.id))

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
    await useTauriInvoke('rename_profile', { gameId: gameStore.selectedGame, profileId: profile.id, newName })
    await gameStore.fetchGame()
    open.value = false
    toast(`Renamed to “${newName}”`)
  }
  catch (err) {
    console.error('Failed to rename profile:', err)
    toast('Couldn’t rename the profile')
  }
  finally {
    isLoading.value = false
  }
}
</script>
