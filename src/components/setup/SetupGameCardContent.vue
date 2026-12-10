<template>
  <game-chip :game-id="gameId" class="size-11 rounded-[9px] text-xs" />
  <span class="flex-1 min-w-0">
    <span class="block font-semibold">{{ name }}</span>
    <span v-if="installed && details" class="block text-[13px] text-muted">
      {{ details }}
    </span>
  </span>
  <span
    class="text-xs font-semibold px-2 py-1 border rounded-full"
    :class="installed ? 'text-ok-fg border-ok-line' : 'text-danger-fg border-danger-line'"
  >
    {{ installed ? $t('setup.game.installed') : $t('setup.game.notFound') }}
  </span>
  <slot />
</template>

<script lang="ts" setup>
defineProps<{
  gameId: Nullable<string>
  name: string
  installed: boolean
  /** Mod counts line, shown under the name. */
  details?: string
}>()
</script>
