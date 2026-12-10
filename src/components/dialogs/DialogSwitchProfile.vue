<template>
  <app-modal
    :open="!!target"
    :title="`Save changes to “${current?.name ?? ''}”?`"
    description="You have unsaved changes. Save them before switching, or discard them."
    @update:open="!$event && (target = null)"
  >
    <template #footer>
      <app-button variant="secondary" @click="target = null">
        Cancel
      </app-button>
      <app-button variant="secondary" @click="discardAndSwitch">
        Discard
      </app-button>
      <app-button :loading="draft.isSaving" @click="saveAndSwitch">
        Save and switch
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
/** The profile to switch to; the dialog is open while it's set. */
const target = defineModel<Nullable<string>>('target', { required: true })

const gameStore = useGameStore()
const draft = useDraftStore()

const current = computed(() => gameStore.getProfile)

function switchToTarget() {
  const id = target.value
  target.value = null
  if (id)
    gameStore.setProfile(id)
}

async function saveAndSwitch() {
  try {
    await draft.save()
    switchToTarget()
  }
  catch {
    // The draft store already told the user
  }
}

function discardAndSwitch() {
  draft.discard()
  switchToTarget()
}
</script>
