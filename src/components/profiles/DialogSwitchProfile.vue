<template>
  <app-modal
    :open="!!target"
    :title="$t('dialogs.switchProfile.title', { name: current?.name ?? '' })"
    :description="$t('dialogs.switchProfile.description')"
    @update:open="!$event && (target = null)"
  >
    <template #footer>
      <app-button variant="secondary" @click="target = null">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button variant="secondary" @click="discardAndSwitch">
        {{ $t('editBar.discard') }}
      </app-button>
      <app-button :loading="draft.isSaving" @click="saveAndSwitch">
        {{ $t('dialogs.switchProfile.submit') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
/** The profile to switch to; the dialog is open while it's set. */
const target = defineModel<Nullable<string>>('target', { required: true })

const currentGame = useCurrentGameStore()
const draft = useDraftStore()

const current = computed(() => currentGame.profile)

function switchToTarget() {
  const id = target.value
  target.value = null
  if (id)
    currentGame.setProfile(id)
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
