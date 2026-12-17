<template>
  <app-modal
    v-model:open="open"
    :title="$t('dialogs.linkGroup.title', { name: currentGame.profile?.name ?? '' })"
    :description="$t('dialogs.linkGroup.description')"
  >
    <div class="flex flex-col gap-1.5">
      <button
        v-for="option in options"
        :key="option.id"
        type="button"
        class="flex items-center gap-2.5 px-3 py-2.5 border border-line-2 rounded-lg bg-transparent text-left hover:bg-hover"
        @click="link(option.id)"
      >
        <span class="flex-1">
          <span class="block font-medium">{{ option.name }}</span>
          <span class="block text-xs text-muted-2">{{ option.meta }}</span>
        </span>
        <span class="text-[13px] text-accent-fg">{{ $t('dialogs.linkGroup.link') }}</span>
      </button>
      <p v-if="!options.length" class="m-0 text-[13px] text-muted-2">
        {{ currentGame.groups.length ? $t('dialogs.linkGroup.allLinked') : $t('groups.empty.title') }}
      </p>
      <button
        type="button"
        class="self-start py-1.5 border-0 bg-transparent text-accent-fg text-[13px] hover:underline"
        @click="goToGroups"
      >
        {{ $t('dialogs.linkGroup.manage') }}
      </button>
    </div>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        {{ $t('common.cancel') }}
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const open = defineModel<boolean>('open', { required: true })

const { t } = useI18n()
const currentGame = useCurrentGameStore()
const draft = useDraftStore()

const options = computed(() => {
  const have = new Set(draft.working.mods.map(m => m.name))
  return currentGame.groups
    .filter(g => !draft.working.groups.includes(g.id))
    .map((g) => {
      const adds = g.mods.filter(name => !have.has(name)).length
      return {
        id: g.id,
        name: g.name,
        meta: `${t('mods.modCount', g.mods.length)} · ${adds
          ? t('dialogs.linkGroup.adds', { count: adds })
          : t('dialogs.linkGroup.allHere')}`,
      }
    })
})

function link(groupId: string) {
  draft.linkGroup(groupId)
  open.value = false
}

function goToGroups() {
  open.value = false
  navigateTo('/groups')
}
</script>
