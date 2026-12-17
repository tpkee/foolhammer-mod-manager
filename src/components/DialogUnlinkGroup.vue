<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.unlinkGroup.title', { group: groupName, profile: profileName })"
    :description="count === undefined
      ? $t('dialogs.unlinkGroup.description')
      : $t('dialogs.unlinkGroup.descriptionCount', count)"
  >
    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
      <app-button variant="secondary" :disabled="loading" @click="emit('confirm', true)">
        {{ $t('dialogs.unlinkGroup.keep') }}
      </app-button>
      <app-button class="!bg-danger-solid" :loading="loading" @click="emit('confirm', false)">
        {{ $t('dialogs.unlinkGroup.remove') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
defineProps<{
  groupName: string
  profileName: string
  /** Mods the unlink would take out of the profile, when known. */
  count?: number
  loading?: boolean
}>()

const emit = defineEmits<{
  /** `keepMods`: the group's mods stay in the profile as its own. */
  confirm: [keepMods: boolean]
}>()

const open = defineModel<boolean>('open', { required: true })
</script>
