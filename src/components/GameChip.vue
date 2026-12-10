<template>
  <span
    aria-hidden="true"
    class="shrink-0 grid place-items-center rounded-[7px] bg-game-bg text-game-fg text-[11px] font-bold overflow-hidden"
  >
    {{ short }}
  </span>
</template>

<script lang="ts" setup>
const props = defineProps<{
  gameId: Nullable<string>
}>()

const SHORT_NAMES: Record<string, string> = {
  1142710: 'WH3',
}

const short = computed(() => SHORT_NAMES[props.gameId ?? ''] ?? '?')
</script>
