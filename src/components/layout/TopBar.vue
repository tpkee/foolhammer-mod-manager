<template>
  <header class="sticky top-0 z-40 flex flex-wrap items-center gap-3 px-6 py-3.5 border-b border-line bg-topbar">
    <profile-switcher />
    <div class="flex-1" />
    <span v-if="currentGame.profile" class="text-[13px] text-muted">
      {{ $t('topBar.modsOn', { enabled: draft.enabledCount, total: draft.totalCount }) }}
    </span>
    <play-button />
  </header>
</template>

<script lang="ts" setup>
const currentGame = useCurrentGameStore()
const draft = useDraftStore()
</script>
