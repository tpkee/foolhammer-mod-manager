<template>
  <app-modal
    v-model:open="open"
    title="Rename mod"
    :description="`File: ${pack}. Leave empty to show the file name.`"
  >
    <form id="rename-mod" @submit.prevent="submit">
      <app-input v-model="name" label="Name" :placeholder="pack" />
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
      <app-button type="submit" form="rename-mod" :loading="isLoading">
        Save name
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const props = defineProps<{
  /** The pack's file name. */
  mod: string
}>()
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const display = useModDisplay()
const { toast } = useToast()

const name = ref('')
const isLoading = ref(false)

const pack = computed(() => props.mod)

watch(open, (open) => {
  if (open)
    name.value = display.customName(pack.value) ?? ''
})

async function submit() {
  isLoading.value = true
  try {
    await useTauriInvoke('rename_mod', {
      gameId: gameStore.selectedGame,
      name: pack.value,
      customName: name.value.trim() || null,
    })
    await gameStore.fetchGame()
    open.value = false
  }
  catch (err) {
    console.error('Failed to rename mod:', err)
    toast('Couldn’t rename the mod')
  }
  finally {
    isLoading.value = false
  }
}
</script>
