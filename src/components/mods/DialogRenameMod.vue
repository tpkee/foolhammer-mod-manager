<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.renameMod.title')"
    :description="$t('dialogs.renameMod.description', { file: pack })"
  >
    <form id="rename-mod" @submit.prevent="submit">
      <app-input v-model="name" :label="$t('common.name')" :placeholder="pack" />
    </form>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button type="submit" form="rename-mod" :loading="isLoading">
        {{ $t('dialogs.renameMod.submit') }}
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

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const display = useModDisplay()
const { toast } = useToastStore()
const { mutateAsync: renameMod } = useRenameMod()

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
    await renameMod({
      gameId: currentGame.gameId,
      name: pack.value,
      customName: name.value.trim() || null,
    })
    open.value = false
  }
  catch (err) {
    console.error('Failed to rename mod:', err)
    toast(t('dialogs.renameMod.error'))
  }
  finally {
    isLoading.value = false
  }
}
</script>
