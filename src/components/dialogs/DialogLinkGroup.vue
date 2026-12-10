<template>
  <app-modal
    v-model:open="open"
    :title="`Link a group to ${gameStore.getProfile?.name ?? ''}`"
    description="Its mods are added to this profile and kept in sync."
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
        <span class="text-[13px] text-accent-fg">Link</span>
      </button>
      <p v-if="!options.length" class="m-0 text-[13px] text-muted-2">
        {{ gameStore.getGroups.length ? 'Every group is already linked.' : 'No groups yet.' }}
      </p>
      <button
        type="button"
        class="self-start py-1.5 border-0 bg-transparent text-accent-fg text-[13px] hover:underline"
        @click="goToGroups"
      >
        Create or edit groups →
      </button>
    </div>

    <template #footer>
      <app-button variant="secondary" @click="open = false">
        Cancel
      </app-button>
    </template>
  </app-modal>
</template>

<script lang="ts" setup>
const open = defineModel<boolean>('open', { required: true })

const gameStore = useGameStore()
const draft = useDraftStore()

const options = computed(() => {
  const have = new Set(draft.working.mods.map(m => m.name))
  return gameStore.getGroups
    .filter(g => !draft.working.groups.includes(g.id))
    .map((g) => {
      const adds = g.mods.filter(name => !have.has(name)).length
      return {
        id: g.id,
        name: g.name,
        meta: `${g.mods.length} mods · ${adds
          ? `adds ${adds}`
          : 'all already here'}`,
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
